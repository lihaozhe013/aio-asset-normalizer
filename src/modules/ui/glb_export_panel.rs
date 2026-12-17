use std::collections::BTreeSet;

use crate::app::App;
use crate::modules::glb::{
    AnimationOutputMode, GlbDocument, GlbExportCatalog, GlbExportPreset, GlbExportSelection,
    RootMotionRemovalMode,
};
use crate::modules::i18n::I18n;
use crate::modules::ui::inspector;
use crate::modules::ui::theme;

pub fn render(app: &mut App, ui: &mut three_d::egui::Ui) {
    let i18n = app.i18n.clone();
    inspector::detail_header(ui, i18n.tr("glb.tab_export"), None);
    let catalog = match app.glb.as_ref().map(|document| document.export_catalog()) {
        Some(Ok(catalog)) => catalog,
        Some(Err(error)) => {
            ui.colored_label(
                theme::WARNING,
                format!("{}: {error}", i18n.tr("glb.export_selection")),
            );
            return;
        }
        None => {
            inspector::hint(ui, i18n.tr("glb.open_hint"));
            return;
        }
    };
    let mut selection = app.glb_export_selection.clone();
    {
        let Some(document) = app.glb.as_ref() else {
            return;
        };
        render_selection_controls(
            ui,
            &i18n,
            document,
            &catalog,
            &mut selection,
            true,
            true,
            true,
        );
    }
    let (validation, summary, bin_size, fresh_estimate) = {
        let Some(document) = app.glb.as_ref() else {
            return;
        };
        let mut validation = document.validate_export_selection(&selection);
        if let Err(error) = crate::modules::operations::glb::validate_edits(
            &selection,
            &app.glb_export_edits(app.bake_root_transform),
        ) {
            validation.errors.push(error.to_string());
        }
        if let Some(error) = app.glb_trim_settings_error(document) {
            validation.errors.push(error);
        }
        let summary = document.summary();
        let bin_size = document.binary_size();
        let needs_estimate = app
            .glb_export_estimate
            .as_ref()
            .is_none_or(|(cached, _)| cached != &selection);
        let fresh_estimate = needs_estimate.then(|| {
            document
                .preview_export_selection(&selection)
                .map_err(|error| error.to_string())
        });
        (validation, summary, bin_size, fresh_estimate)
    };
    if let Some(estimate) = fresh_estimate {
        app.glb_export_estimate = Some((selection.clone(), estimate));
    }
    ui.add_space(6.0);
    render_validation(ui, &i18n, &validation);
    inspector::group_title(ui, i18n.tr("glb.export_source"));
    inspector::key_value_grid(
        ui,
        "glb_export_source_grid",
        &[
            (i18n.tr("glb.scenes").to_owned(), summary.scenes.to_string()),
            (i18n.tr("glb.nodes").to_owned(), summary.nodes.to_string()),
            (i18n.tr("glb.meshes").to_owned(), summary.meshes.to_string()),
            (
                i18n.tr("glb.materials").to_owned(),
                summary.materials.to_string(),
            ),
            (i18n.tr("glb.skins").to_owned(), summary.skins.to_string()),
            (
                i18n.tr("glb.animations").to_owned(),
                summary.animations.to_string(),
            ),
            (i18n.tr("glb.images").to_owned(), summary.images.to_string()),
            (i18n.tr("glb.bin_size").to_owned(), bin_size.to_string()),
        ],
    );
    ui.add_space(6.0);
    if validation.is_valid() {
        if let Some((_, estimate)) = app.glb_export_estimate.as_ref() {
            match estimate {
                Ok(report) => {
                    inspector::group_title(ui, i18n.tr("glb.export_estimate"));
                    inspector::key_value_grid(
                        ui,
                        "glb_export_estimate_grid",
                        &[
                            (
                                i18n.tr("glb.scenes").to_owned(),
                                report.output.scenes.to_string(),
                            ),
                            (
                                i18n.tr("glb.nodes").to_owned(),
                                report.output.nodes.to_string(),
                            ),
                            (
                                i18n.tr("glb.meshes").to_owned(),
                                report.output.meshes.to_string(),
                            ),
                            (
                                i18n.tr("glb.materials").to_owned(),
                                report.output.materials.to_string(),
                            ),
                            (
                                i18n.tr("glb.skins").to_owned(),
                                report.output.skins.to_string(),
                            ),
                            (
                                i18n.tr("glb.animations").to_owned(),
                                report.output.animations.to_string(),
                            ),
                            (
                                i18n.tr("glb.images").to_owned(),
                                report.output.images.to_string(),
                            ),
                            (
                                i18n.tr("glb.bin_size").to_owned(),
                                report.output_bin_bytes.to_string(),
                            ),
                            (
                                i18n.tr("glb.glb_size").to_owned(),
                                report.output_glb_bytes.to_string(),
                            ),
                        ],
                    );
                }
                Err(error) => {
                    ui.colored_label(
                        theme::WARNING,
                        format!("{}: {error}", i18n.tr("glb.export_estimate")),
                    );
                }
            }
        }
        inspector::hint(ui, i18n.tr("glb.export_estimate_hint"));
    }
    ui.add_space(6.0);
    ui.checkbox(
        &mut app.output_overwrite,
        i18n.tr("common.overwrite_outputs"),
    );
    app.glb_export_selection = selection;
    if app.task_busy {
        ui.label(i18n.tr("glb.export_busy"));
    } else if ui.button(i18n.tr("glb.export_button")).clicked() {
        app.export_glb();
    }
}

// Immediate-mode egui render helper; the flag arguments shape which control
// groups the panel shows, and a struct would hide that per-call variation.
#[allow(clippy::too_many_arguments)]
pub fn render_selection_controls(
    ui: &mut three_d::egui::Ui,
    i18n: &I18n,
    document: &GlbDocument,
    catalog: &GlbExportCatalog,
    selection: &mut GlbExportSelection,
    show_skin: bool,
    show_animations: bool,
    show_root_motion: bool,
) {
    use three_d::egui::*;

    let previous_preset = selection.preset;
    ComboBox::from_label(i18n.tr("glb.export_preset"))
        .selected_text(preset_label(i18n, selection.preset))
        .show_ui(ui, |ui| {
            for preset in [
                GlbExportPreset::PreserveAll,
                GlbExportPreset::CharacterPackage,
                GlbExportPreset::SkeletonAnimation,
            ] {
                ui.selectable_value(&mut selection.preset, preset, preset_label(i18n, preset));
            }
        });
    if previous_preset != selection.preset {
        if selection.preset == GlbExportPreset::PreserveAll {
            selection.animation_output = AnimationOutputMode::Combined;
            selection.remove_root_motion = false;
            selection.root_motion_removal_mode = RootMotionRemovalMode::default();
            selection.root_motion_node_override = None;
        }
        if selection.preset != GlbExportPreset::PreserveAll && selection.selected_nodes.is_empty() {
            selection.selected_nodes = catalog
                .scenes
                .get(selection.scene_index)
                .map(|scene| scene.roots.iter().copied().collect())
                .unwrap_or_default();
        }
        if selection.preset == GlbExportPreset::SkeletonAnimation && selection.skin_index.is_none()
        {
            selection.skin_index = catalog.skins.first().map(|skin| skin.index);
        }
    }

    if catalog.scenes.is_empty() {
        ui.colored_label(theme::WARNING, i18n.tr("glb.export_no_scenes"));
    } else {
        let previous_scene = selection.scene_index;
        selection.scene_index = selection
            .scene_index
            .min(catalog.scenes.len().saturating_sub(1));
        ComboBox::from_label(i18n.tr("glb.export_scene"))
            .selected_text(scene_label(i18n, catalog, selection.scene_index))
            .show_ui(ui, |ui| {
                for scene in &catalog.scenes {
                    ui.selectable_value(
                        &mut selection.scene_index,
                        scene.index,
                        scene_label_from_scene(scene),
                    );
                }
            });
        if previous_scene != selection.scene_index {
            selection.selected_nodes = catalog
                .scenes
                .get(selection.scene_index)
                .map(|scene| scene.roots.iter().copied().collect())
                .unwrap_or_default();
            selection.selected_primitives.clear();
        }
    }

    if show_skin {
        if catalog.skins.is_empty() {
            ui.colored_label(theme::WARNING, i18n.tr("glb.export_no_skins"));
        } else {
            selection.skin_index = selection
                .skin_index
                .filter(|index| *index < catalog.skins.len());
            ComboBox::from_label(i18n.tr("glb.export_skin"))
                .selected_text(skin_label(i18n, catalog, selection.skin_index))
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut selection.skin_index,
                        None,
                        i18n.tr("glb.export_no_skin"),
                    );
                    for skin in &catalog.skins {
                        ui.selectable_value(
                            &mut selection.skin_index,
                            Some(skin.index),
                            format!(
                                "{} ({} {})",
                                skin.name,
                                skin.joint_count,
                                i18n.tr("bvh.joints")
                            ),
                        );
                    }
                });
        }
    }

    if selection.preset == GlbExportPreset::CharacterPackage {
        render_node_selection(ui, i18n, catalog, selection);
    } else if selection.preset == GlbExportPreset::SkeletonAnimation {
        ui.label(i18n.tr("glb.export_skeleton_hint"));
    }

    if show_animations {
        render_animation_selection(ui, i18n, catalog, selection);
    }
    if show_root_motion {
        render_root_motion_controls(ui, i18n, document, catalog, selection);
    }
}

fn render_node_selection(
    ui: &mut three_d::egui::Ui,
    i18n: &I18n,
    catalog: &GlbExportCatalog,
    selection: &mut GlbExportSelection,
) {
    ui.label(i18n.tr("glb.export_nodes"));
    ui.horizontal(|ui| {
        if ui.button(i18n.tr("glb.export_select_all")).clicked() {
            selection.selected_nodes = catalog
                .scenes
                .get(selection.scene_index)
                .map(|scene| scene.roots.iter().copied().collect())
                .unwrap_or_default();
        }
        if ui.button(i18n.tr("glb.export_select_none")).clicked() {
            selection.selected_nodes.clear();
        }
    });
    let roots = catalog
        .scenes
        .get(selection.scene_index)
        .map(|scene| scene.roots.clone())
        .unwrap_or_default();
    let has_roots = !roots.is_empty();
    let mut rendered_meshes = BTreeSet::new();
    for root in roots {
        render_node(
            ui,
            i18n,
            catalog,
            selection,
            root,
            false,
            0,
            &mut rendered_meshes,
        );
    }
    if !has_roots {
        ui.colored_label(theme::WARNING, i18n.tr("glb.export_no_nodes"));
    }
}

// Recursive immediate-mode tree renderer; depth and ancestor state change per
// recursion level, so bundling them would obscure the recursion itself.
#[allow(clippy::too_many_arguments)]
fn render_node(
    ui: &mut three_d::egui::Ui,
    i18n: &I18n,
    catalog: &GlbExportCatalog,
    selection: &mut GlbExportSelection,
    node_index: usize,
    selected_ancestor: bool,
    depth: usize,
    rendered_meshes: &mut BTreeSet<usize>,
) {
    use three_d::egui::*;

    let Some(node) = catalog.nodes.get(node_index) else {
        return;
    };
    let explicitly_selected = selection.selected_nodes.contains(&node_index);
    let mut checked = explicitly_selected || selected_ancestor;
    ui.horizontal(|ui| {
        ui.add_space(depth as f32 * 12.0);
        let label = format!(
            "{} [{}]{}",
            node.name,
            node.index,
            node.mesh
                .map(|mesh| i18n.text("common.mesh_suffix", &[("index", mesh.to_string())]))
                .unwrap_or_default()
        );
        let changed = ui
            .add_enabled(!selected_ancestor, Checkbox::new(&mut checked, label))
            .changed();
        if changed && !selected_ancestor {
            if checked {
                selection.selected_nodes.insert(node_index);
            } else {
                selection.selected_nodes.remove(&node_index);
            }
        }
    });

    if let Some(mesh_index) = node.mesh {
        if rendered_meshes.insert(mesh_index) {
            render_mesh_primitives(ui, i18n, catalog, selection, mesh_index, depth + 1);
        }
    }
    let child_selected = selected_ancestor || explicitly_selected;
    for child in &node.children {
        render_node(
            ui,
            i18n,
            catalog,
            selection,
            *child,
            child_selected,
            depth + 1,
            rendered_meshes,
        );
    }
}

fn render_mesh_primitives(
    ui: &mut three_d::egui::Ui,
    i18n: &I18n,
    catalog: &GlbExportCatalog,
    selection: &mut GlbExportSelection,
    mesh_index: usize,
    depth: usize,
) {
    let Some(mesh) = catalog.meshes.get(mesh_index) else {
        return;
    };
    ui.indent(format!("mesh-{mesh_index}"), |ui| {
        ui.label(i18n.text(
            "common.mesh_label",
            &[
                ("index", mesh.index.to_string()),
                ("name", mesh.name.clone()),
            ],
        ));
        let all_primitives = mesh
            .primitives
            .iter()
            .map(|primitive| primitive.index)
            .collect::<BTreeSet<_>>();
        for primitive in &mesh.primitives {
            let mut checked = selection
                .selected_primitives
                .get(&mesh_index)
                .map(|values| values.contains(&primitive.index))
                .unwrap_or(true);
            let mut label = i18n.text(
                "common.primitive_label",
                &[("index", primitive.index.to_string())],
            );
            if let Some(material) = primitive.material {
                label.push_str(
                    &i18n.text("common.material_suffix", &[("index", material.to_string())]),
                );
            }
            let label = format!("{}{}", " ".repeat(depth), label);
            if ui.checkbox(&mut checked, label).changed() {
                let values = selection
                    .selected_primitives
                    .entry(mesh_index)
                    .or_insert_with(|| all_primitives.clone());
                if checked {
                    values.insert(primitive.index);
                } else {
                    values.remove(&primitive.index);
                }
                if values.len() == all_primitives.len() {
                    selection.selected_primitives.remove(&mesh_index);
                }
            }
        }
    });
}

fn render_animation_selection(
    ui: &mut three_d::egui::Ui,
    i18n: &I18n,
    catalog: &GlbExportCatalog,
    selection: &mut GlbExportSelection,
) {
    use three_d::egui::*;

    ui.separator();
    ui.label(i18n.tr("glb.export_animations"));
    let enabled = selection.preset != GlbExportPreset::PreserveAll;
    ui.horizontal(|ui| {
        if ui
            .add_enabled(enabled, Button::new(i18n.tr("glb.export_select_all")))
            .clicked()
        {
            selection.selected_animations = catalog
                .animations
                .iter()
                .map(|animation| animation.index)
                .collect();
        }
        if ui
            .add_enabled(enabled, Button::new(i18n.tr("glb.export_select_none")))
            .clicked()
        {
            selection.selected_animations.clear();
        }
    });
    if catalog.animations.is_empty() {
        ui.colored_label(theme::INFO, i18n.tr("glb.export_no_animations"));
    } else {
        for animation in &catalog.animations {
            let mut checked = selection.selected_animations.contains(&animation.index);
            if ui
                .add_enabled(
                    enabled,
                    Checkbox::new(
                        &mut checked,
                        format!("{} [{}]", animation.name, animation.index),
                    ),
                )
                .changed()
            {
                if checked {
                    selection.selected_animations.insert(animation.index);
                } else {
                    selection.selected_animations.remove(&animation.index);
                }
            }
        }
    }
    ComboBox::from_label(i18n.tr("glb.export_animation_output"))
        .selected_text(match selection.animation_output {
            AnimationOutputMode::Combined => i18n.tr("glb.export_combined"),
            AnimationOutputMode::Split => i18n.tr("glb.export_split"),
        })
        .show_ui(ui, |ui| {
            let combined = selection.animation_output == AnimationOutputMode::Combined;
            if ui
                .add_enabled(
                    enabled,
                    Button::selectable(combined, i18n.tr("glb.export_combined")),
                )
                .clicked()
            {
                selection.animation_output = AnimationOutputMode::Combined;
            }
            let split = selection.animation_output == AnimationOutputMode::Split;
            if ui
                .add_enabled(
                    enabled && !catalog.animations.is_empty(),
                    Button::selectable(split, i18n.tr("glb.export_split")),
                )
                .clicked()
            {
                selection.animation_output = AnimationOutputMode::Split;
            }
        });
    if !enabled {
        ui.label(i18n.tr("glb.export_preserve_hint"));
    }
}

fn render_root_motion_controls(
    ui: &mut three_d::egui::Ui,
    i18n: &I18n,
    document: &GlbDocument,
    catalog: &GlbExportCatalog,
    selection: &mut GlbExportSelection,
) {
    use three_d::egui::*;

    if selection.preset == GlbExportPreset::PreserveAll {
        selection.remove_root_motion = false;
        selection.root_motion_removal_mode = RootMotionRemovalMode::default();
        selection.root_motion_node_override = None;
    }
    let enabled = selection.preset != GlbExportPreset::PreserveAll
        && !selection.selected_animations.is_empty();
    ui.separator();
    ui.add_enabled(
        enabled,
        Checkbox::new(
            &mut selection.remove_root_motion,
            i18n.tr("glb.export_remove_root_motion"),
        ),
    );
    if !enabled || !selection.remove_root_motion {
        if selection.preset == GlbExportPreset::PreserveAll {
            ui.label(i18n.tr("glb.export_root_motion_preserve_hint"));
        } else if selection.selected_animations.is_empty() {
            ui.label(i18n.tr("glb.export_root_motion_animation_hint"));
        }
        return;
    }

    ComboBox::from_label(i18n.tr("glb.export_root_motion_mode"))
        .selected_text(match selection.root_motion_removal_mode {
            RootMotionRemovalMode::HorizontalXZ => i18n.tr("glb.export_root_motion_horizontal"),
            RootMotionRemovalMode::AllTranslation => i18n.tr("glb.export_root_motion_all"),
        })
        .show_ui(ui, |ui| {
            ui.selectable_value(
                &mut selection.root_motion_removal_mode,
                RootMotionRemovalMode::HorizontalXZ,
                i18n.tr("glb.export_root_motion_horizontal"),
            );
            ui.selectable_value(
                &mut selection.root_motion_removal_mode,
                RootMotionRemovalMode::AllTranslation,
                i18n.tr("glb.export_root_motion_all"),
            );
        });

    let info = document.root_motion_info(selection);
    let mut candidates = info
        .as_ref()
        .map(|info| info.candidates.clone())
        .unwrap_or_else(|_| catalog.nodes.iter().map(|node| node.index).collect());
    if let Some(override_node) = selection.root_motion_node_override {
        candidates.push(override_node);
    }
    candidates.sort_unstable();
    candidates.dedup();

    let automatic_text = info
        .as_ref()
        .ok()
        .and_then(|info| info.resolved_node)
        .and_then(|node| catalog.nodes.get(node))
        .map(|node| {
            format!(
                "{} ({})",
                i18n.tr("glb.export_root_motion_auto"),
                node_label(node)
            )
        })
        .unwrap_or_else(|| i18n.tr("glb.export_root_motion_auto").to_owned());
    let selected_text = selection
        .root_motion_node_override
        .and_then(|node| catalog.nodes.get(node).map(node_label))
        .unwrap_or(automatic_text);
    ComboBox::from_label(i18n.tr("glb.export_root_motion_node"))
        .selected_text(selected_text)
        .show_ui(ui, |ui| {
            ui.selectable_value(
                &mut selection.root_motion_node_override,
                None,
                i18n.tr("glb.export_root_motion_auto"),
            );
            for node_index in &candidates {
                let label = catalog
                    .nodes
                    .get(*node_index)
                    .map(node_label)
                    .unwrap_or_else(|| {
                        i18n.text("common.node_label", &[("index", node_index.to_string())])
                    });
                ui.selectable_value(
                    &mut selection.root_motion_node_override,
                    Some(*node_index),
                    label,
                );
            }
        });
    ui.label(match selection.root_motion_removal_mode {
        RootMotionRemovalMode::HorizontalXZ => i18n.tr("glb.export_root_motion_horizontal_hint"),
        RootMotionRemovalMode::AllTranslation => i18n.tr("glb.export_root_motion_all_hint"),
    });
    if let Err(error) = info {
        ui.colored_label(
            theme::WARNING,
            format!("{}: {error}", i18n.tr("glb.export_root_motion_node")),
        );
    }
}

fn node_label(node: &crate::modules::glb::GlbExportNode) -> String {
    format!("{} [{}]", node.name, node.index)
}

fn render_validation(
    ui: &mut three_d::egui::Ui,
    i18n: &I18n,
    validation: &crate::modules::glb::GlbExportValidation,
) {
    if validation.is_valid() {
        ui.colored_label(theme::SUCCESS, i18n.tr("glb.export_valid"));
    } else {
        ui.colored_label(theme::WARNING, i18n.tr("glb.export_invalid"));
        for error in validation.errors.iter().take(6) {
            ui.label(error);
        }
    }
    for warning in validation.warnings.iter().take(4) {
        ui.colored_label(
            theme::WARNING,
            i18n.text("common.warning_prefix", &[("message", warning.clone())]),
        );
    }
}

fn preset_label(i18n: &I18n, preset: GlbExportPreset) -> String {
    i18n.tr(match preset {
        GlbExportPreset::PreserveAll => "glb.export_preset_all",
        GlbExportPreset::CharacterPackage => "glb.export_preset_character",
        GlbExportPreset::SkeletonAnimation => "glb.export_preset_skeleton",
    })
    .to_owned()
}

fn scene_label(i18n: &I18n, catalog: &GlbExportCatalog, index: usize) -> String {
    catalog
        .scenes
        .get(index)
        .map(scene_label_from_scene)
        .unwrap_or_else(|| i18n.text("common.scene_label", &[("index", index.to_string())]))
}

fn scene_label_from_scene(scene: &crate::modules::glb::GlbExportScene) -> String {
    format!("{} [{}]", scene.name, scene.index)
}

fn skin_label(i18n: &I18n, catalog: &GlbExportCatalog, index: Option<usize>) -> String {
    index
        .and_then(|index| catalog.skins.get(index))
        .map(|skin| format!("{} [{}]", skin.name, skin.index))
        .unwrap_or_else(|| i18n.tr("common.none").to_owned())
}
