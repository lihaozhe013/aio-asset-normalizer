use crate::app::App;
use crate::app_glb_batch::{GlbInspectorScope, GlbInspectorSection};
use crate::modules::glb::{TextureSlot, UpAxisPreset};
use crate::modules::ui::glb_batch_panel;
use crate::modules::ui::glb_export_panel;
use crate::modules::ui::inspector;
use crate::modules::ui::skeleton_panel::{self, SkeletonPanelContext};
use crate::modules::ui::theme;
use egui_phosphor::regular::{
    ARROWS_OUT_CARDINAL, BONE, EXPORT, IMAGE, LIST_BULLETS, STACK, SWAP, WAVEFORM,
};
use three_d::egui::{Button, ComboBox, CornerRadius, DragValue, Frame, Margin, RichText};

const SECTIONS: [GlbInspectorSection; 7] = [
    GlbInspectorSection::Overview,
    GlbInspectorSection::Skeleton,
    GlbInspectorSection::Transform,
    GlbInspectorSection::Animation,
    GlbInspectorSection::Resources,
    GlbInspectorSection::Retarget,
    GlbInspectorSection::Export,
];

const SECTION_ICONS: [&str; 7] = [
    LIST_BULLETS,
    BONE,
    ARROWS_OUT_CARDINAL,
    WAVEFORM,
    IMAGE,
    SWAP,
    EXPORT,
];

pub fn render(app: &mut App, ui: &mut three_d::egui::Ui) {
    let selected_files = app.file_tree.selected_files();
    app.observe_glb_selection(&selected_files);
    let i18n = app.i18n.clone();
    let batch_count = app.file_tree.selected_count();

    let mut entries: Vec<inspector::NavEntry> = SECTIONS
        .iter()
        .zip(SECTION_ICONS)
        .map(|(section, icon)| {
            inspector::NavEntry::enabled(icon, i18n.tr(section_label_key(*section)).to_owned())
        })
        .collect();
    entries.push(inspector::NavEntry {
        icon: STACK,
        label: i18n.tr("glb.tab_batch").to_owned(),
        badge: (batch_count > 0).then(|| batch_count.to_string()),
        enabled: batch_count > 0,
        hint: (batch_count == 0).then(|| i18n.tr("glb.batch_select_hint").to_owned()),
    });

    let batch_scope = app.glb_batch.scope == GlbInspectorScope::Batch;
    let section = app.glb_batch.current_section;
    let selected_index = if batch_scope {
        SECTIONS.len()
    } else {
        SECTIONS
            .iter()
            .position(|candidate| *candidate == section)
            .unwrap_or(0)
    };

    render_retarget_preview_banner(app, ui);

    let clicked = inspector::show(ui, "glb_inspector", &entries, selected_index, |ui| {
        if batch_scope {
            glb_batch_panel::render(app, ui);
            return;
        }
        match section {
            GlbInspectorSection::Overview => render_overview(app, ui),
            GlbInspectorSection::Skeleton => render_skeleton(app, ui),
            GlbInspectorSection::Transform => render_transform(app, ui),
            GlbInspectorSection::Animation => render_animation(app, ui),
            GlbInspectorSection::Resources => render_resources(app, ui),
            GlbInspectorSection::Retarget => render_retarget(app, ui),
            GlbInspectorSection::Export => glb_export_panel::render(app, ui),
        }
    });
    if let Some(index) = clicked {
        if index == SECTIONS.len() {
            app.glb_batch.scope = GlbInspectorScope::Batch;
        } else {
            app.glb_batch.scope = GlbInspectorScope::Current;
            app.glb_batch.current_section = SECTIONS[index];
        }
    }
}

fn section_label_key(section: GlbInspectorSection) -> &'static str {
    match section {
        GlbInspectorSection::Overview => "glb.tab_overview",
        GlbInspectorSection::Skeleton => "glb.tab_skeleton",
        GlbInspectorSection::Transform => "glb.tab_transform",
        GlbInspectorSection::Animation => "glb.tab_animation",
        GlbInspectorSection::Resources => "glb.tab_resources",
        GlbInspectorSection::Retarget => "glb.tab_retarget",
        GlbInspectorSection::Export => "glb.tab_export",
    }
}

/// Keep the active retarget preview visible regardless of the selected section.
fn render_retarget_preview_banner(app: &mut App, ui: &mut three_d::egui::Ui) {
    if !app.glb_retarget_preview_active {
        return;
    }
    Frame::NONE
        .fill(theme::CARD)
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(theme::INFO, app.i18n.tr("glb.retarget_preview_active"));
                if ui
                    .button(app.i18n.tr("glb.exit_retarget_preview"))
                    .clicked()
                {
                    app.exit_glb_retarget_preview();
                }
            });
        });
    ui.add_space(6.0);
}

fn render_overview(app: &mut App, ui: &mut three_d::egui::Ui) {
    let i18n = app.i18n.clone();
    inspector::detail_header(ui, i18n.tr("glb.tab_overview"), None);
    let Some(document) = app.glb.as_ref() else {
        inspector::hint(ui, i18n.tr("glb.open_hint"));
        return;
    };
    let source_label = document
        .source_path
        .as_ref()
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| i18n.tr("glb.unsaved").to_owned());
    let summary = document.summary();
    let extensions = (!summary.extensions.is_empty())
        .then(|| i18n.text("glb.extensions", &[("list", summary.extensions.join(", "))]));
    let named_items: Vec<(String, Vec<String>)> = [
        ("glb.scene_names", document.scene_names()),
        ("glb.node_names", document.node_names()),
        ("glb.mesh_names", document.mesh_names()),
        ("glb.material_names", document.material_names()),
        ("glb.animation_names", document.animation_names()),
    ]
    .into_iter()
    .map(|(key, names)| (i18n.tr(key).to_owned(), names))
    .collect();
    let rows = [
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
    ];

    ui.label(
        RichText::new(source_label)
            .monospace()
            .color(theme::TEXT_MUTED),
    );
    ui.add_space(8.0);
    inspector::key_value_grid(ui, "glb_summary_grid", &rows);
    if let Some(extensions) = extensions {
        ui.add_space(4.0);
        inspector::hint(ui, &extensions);
    }
    for (label, names) in named_items {
        if names.is_empty() {
            continue;
        }
        inspector::group_title(ui, &format!("{label} ({})", names.len()));
        ui.label(RichText::new(names.join(", ")).color(theme::TEXT));
    }
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(6.0);
    if ui.button(i18n.tr("glb.standardize")).clicked() {
        app.standardize();
    }
}

fn render_skeleton(app: &mut App, ui: &mut three_d::egui::Ui) {
    let i18n = app.i18n.clone();
    inspector::detail_header(ui, i18n.tr("skeleton.title"), None);
    if !app.glb_retarget_preview_active {
        if app.canvas.has_glb_skeleton() {
            let status_key = if app.canvas.is_glb_skeleton_only_preview() {
                "glb.skeleton_preview"
            } else {
                "glb.skeleton_preview_active"
            };
            ui.colored_label(theme::INFO, i18n.tr(status_key));
            ui.checkbox(
                &mut app.canvas.show_glb_skeleton,
                i18n.tr("glb.show_skeleton"),
            );
            ui.add_space(6.0);
        } else {
            inspector::hint(ui, i18n.tr("glb.skeleton_unavailable"));
            ui.add_space(6.0);
        }
    }
    let context = if app.glb_retarget_preview_active {
        SkeletonPanelContext::Bvh {
            include_source_fit: false,
        }
    } else {
        SkeletonPanelContext::Glb
    };
    skeleton_panel::render(app, ui, context);
}

fn render_transform(app: &mut App, ui: &mut three_d::egui::Ui) {
    let i18n = app.i18n.clone();
    inspector::detail_header(ui, i18n.tr("glb.tab_transform"), None);
    inspector::group(ui, i18n.tr("glb.orientation"), |ui| {
        inspector::hint(ui, i18n.tr("glb.orientation_hint"));
        inspector::hint(ui, i18n.tr("glb.preview_hint"));
        ui.add_space(4.0);
        let selected_text =
            match UpAxisPreset::from_correction_euler_degrees(app.orientation_euler_degrees) {
                Some(preset) => i18n.tr(preset.label_key()),
                None => i18n.tr("glb.up_axis.custom"),
            };
        ComboBox::from_label(i18n.tr("glb.up_axis"))
            .selected_text(selected_text)
            .show_ui(ui, |ui| {
                for preset in UpAxisPreset::ALL {
                    let label = i18n.tr(preset.label_key());
                    let is_selected =
                        UpAxisPreset::from_correction_euler_degrees(app.orientation_euler_degrees)
                            == Some(preset);
                    if ui.selectable_label(is_selected, label).clicked() {
                        app.orientation_euler_degrees = preset.correction_euler_degrees();
                        app.mark_root_preview_dirty();
                        tracing::info!(
                            target: "glb_editor",
                            preset = ?preset,
                            "Applied up-axis preset"
                        );
                    }
                }
            });
        for (label, index) in [("X", 0), ("Y", 1), ("Z", 2)] {
            ui.horizontal(|ui| {
                ui.label(label);
                if ui
                    .add(
                        DragValue::new(&mut app.orientation_euler_degrees[index])
                            .speed(1.0)
                            .suffix("°"),
                    )
                    .changed()
                {
                    app.mark_root_preview_dirty();
                }
            });
        }
        if ui.button(i18n.tr("glb.reset_rotation")).clicked() {
            app.reset_root_orientation();
        }
        ui.add_space(4.0);
        if ui
            .checkbox(
                &mut app.bake_root_transform,
                i18n.tr("glb.bake_root_transform"),
            )
            .changed()
        {
            app.glb_export_estimate = None;
        }
        inspector::hint(ui, i18n.tr("glb.bake_root_transform_hint"));
    });

    inspector::group(ui, i18n.tr("glb.transform"), |ui| {
        ui.horizontal(|ui| {
            ui.label(i18n.tr("glb.scale"));
            if ui
                .add(
                    DragValue::new(&mut app.root_scale)
                        .speed(0.01)
                        .range(0.001..=1000.0),
                )
                .changed()
            {
                app.mark_root_preview_dirty();
            }
            if ui.button(i18n.tr("glb.reset_scale")).clicked() {
                app.reset_root_scale();
            }
        });
        for (label, index) in [("X", 0), ("Y", 1), ("Z", 2)] {
            ui.horizontal(|ui| {
                ui.label(format!("Δ{label}"));
                if ui
                    .add(DragValue::new(&mut app.root_translation[index]).speed(0.01))
                    .changed()
                {
                    app.mark_root_preview_dirty();
                }
            });
        }
        if ui.button(i18n.tr("glb.reset_translation")).clicked() {
            app.reset_root_translation();
        }
    });
    if let Some(error) = app.root_preview_error() {
        ui.colored_label(theme::WARNING, error);
    }
}

fn render_animation(app: &mut App, ui: &mut three_d::egui::Ui) {
    let i18n = app.i18n.clone();
    inspector::detail_header(
        ui,
        i18n.tr("glb.tab_animation"),
        Some(i18n.tr("glb.timeline_hint")),
    );
    let animation_count = app
        .glb
        .as_ref()
        .map(|document| document.summary().animations);
    let Some(animation_count) = animation_count else {
        inspector::hint(ui, i18n.tr("glb.open_hint"));
        return;
    };
    if animation_count == 0 {
        ui.colored_label(theme::INFO, i18n.tr("glb.no_animations"));
        return;
    }

    let entries = app.glb_animation_entries();
    let selected_index = app.glb_animation_index.min(entries.len().saturating_sub(1));
    inspector::group(ui, i18n.tr("glb.animation_preview"), |ui| {
        if let Some((name, duration, playable, unsupported)) = entries.get(selected_index) {
            ui.horizontal(|ui| {
                ui.label(RichText::new(i18n.tr("glb.active_animation")).color(theme::TEXT_MUTED));
                ui.label(RichText::new(name).strong());
            });
            if !playable {
                ui.colored_label(
                    theme::WARNING,
                    format!("{}: {}", i18n.tr("glb.unsupported"), unsupported),
                );
            }
            ui.horizontal(|ui| {
                ui.label(i18n.tr("glb.animation_rate"));
                if ui
                    .add(
                        DragValue::new(&mut app.glb_animation_rate)
                            .range(0.05..=8.0)
                            .speed(0.05)
                            .suffix("x"),
                    )
                    .changed()
                {
                    app.glb_export_estimate = None;
                }
                let can_reset = (app.glb_animation_rate - 1.0).abs() > f32::EPSILON;
                if ui
                    .add_enabled(can_reset, Button::new(i18n.tr("glb.reset_rate")))
                    .clicked()
                {
                    app.reset_glb_animation_rate();
                }
            });
            inspector::hint(ui, i18n.tr("glb.animation_rate_hint"));
            ui.label(format!("{}: {:.3}s", i18n.tr("glb.duration"), duration));
        }
    });

    inspector::group(ui, i18n.tr("glb.trim_animation"), |ui| {
        let mut trim_changed = ui
            .checkbox(&mut app.trim_enabled, i18n.tr("glb.trim_enabled"))
            .changed();
        ui.horizontal(|ui| {
            ui.label(i18n.tr("glb.animation_index"));
            trim_changed |= ui
                .add_enabled(
                    app.trim_enabled,
                    DragValue::new(&mut app.trim_animation)
                        .range(0..=animation_count.saturating_sub(1)),
                )
                .changed();
        });
        let trim_last = app
            .glb
            .as_ref()
            .and_then(|document| document.animation_time_range(app.trim_animation).ok())
            .map(|(_, last)| last)
            .filter(|last| last.is_finite() && *last > 0.0);
        ui.horizontal(|ui| {
            ui.label(i18n.tr("glb.start"));
            let mut start_drag = DragValue::new(&mut app.trim_start).speed(0.001);
            let mut end_drag = DragValue::new(&mut app.trim_end).speed(0.001);
            if let Some(last) = trim_last {
                start_drag = start_drag.range(0.0..=last);
                end_drag = end_drag.range(0.0..=last);
            }
            trim_changed |= ui.add_enabled(app.trim_enabled, start_drag).changed();
            ui.label(i18n.tr("glb.end"));
            trim_changed |= ui.add_enabled(app.trim_enabled, end_drag).changed();
        });
        if trim_changed {
            app.trim_setting_changed();
        }
    });

    inspector::group(ui, i18n.tr("glb.smart_loop"), |ui| {
        let mut smart_loop_changed = ui
            .checkbox(&mut app.smart_loop_enabled, i18n.tr("glb.smart_loop"))
            .changed();
        ui.horizontal(|ui| {
            ui.label(i18n.tr("glb.smart_loop_transition"));
            smart_loop_changed |= ui
                .add_enabled(
                    app.smart_loop_enabled,
                    DragValue::new(&mut app.smart_loop_transition)
                        .range(0.01..=2.0)
                        .speed(0.001)
                        .fixed_decimals(3)
                        .suffix("s"),
                )
                .changed();
        });
        inspector::hint(ui, i18n.tr("glb.smart_loop_hint"));
        if smart_loop_changed {
            app.smart_loop_setting_changed();
        }
    });
}

fn render_resources(app: &mut App, ui: &mut three_d::egui::Ui) {
    let i18n = app.i18n.clone();
    inspector::detail_header(
        ui,
        i18n.tr("glb.tab_resources"),
        Some(i18n.tr("glb.replacements_hint")),
    );
    let mesh_count = app.glb.as_ref().map(|document| document.summary().meshes);
    let Some(mesh_count) = mesh_count else {
        inspector::hint(ui, i18n.tr("glb.open_hint"));
        return;
    };
    inspector::group(ui, i18n.tr("glb.texture_target"), |ui| {
        ui.horizontal(|ui| {
            ui.label(i18n.tr("glb.texture_mesh"));
            ui.add(DragValue::new(&mut app.texture_mesh).range(0..=mesh_count.saturating_sub(1)));
            ui.label(i18n.tr("glb.texture_primitive"));
            ui.add(DragValue::new(&mut app.texture_primitive).range(0..=64));
        });
        ComboBox::from_label(i18n.tr("glb.texture_slot"))
            .selected_text(app.texture_slot.label())
            .show_ui(ui, |ui| {
                for slot in TextureSlot::ALL {
                    ui.selectable_value(&mut app.texture_slot, slot, slot.label());
                }
            });
        ui.checkbox(
            &mut app.texture_duplicate_shared,
            i18n.tr("glb.texture_duplicate_shared"),
        );
        if ui.button(i18n.tr("glb.replace_texture")).clicked() {
            app.replace_glb_texture();
        }
    });
    ui.add_enabled(false, Button::new(i18n.tr("glb.replace_skeleton")));
}

fn render_retarget(app: &mut App, ui: &mut three_d::egui::Ui) {
    let i18n = app.i18n.clone();
    inspector::detail_header(
        ui,
        i18n.tr("glb.retarget.title"),
        Some(i18n.tr("glb.retarget.hint")),
    );

    inspector::group(ui, i18n.tr("glb.retarget.target"), |ui| {
        if ui.button(i18n.tr("common.choose_target_glb")).clicked() {
            app.import_glb_retarget_target();
        }
        if let Some(path) = app.glb_retarget_target_path.as_ref() {
            ui.label(
                RichText::new(path.display().to_string())
                    .monospace()
                    .color(theme::TEXT_MUTED),
            );
        } else {
            inspector::hint(ui, i18n.tr("glb.retarget.no_target"));
        }
        let target_skin_count = app
            .glb_retarget_target
            .as_ref()
            .map(|target| target.summary().skins)
            .unwrap_or(0);
        let source_skin_count = app
            .glb
            .as_ref()
            .map(|source| source.summary().skins)
            .unwrap_or(0);
        if target_skin_count > 0 && source_skin_count > 0 {
            let mut changed = false;
            ComboBox::from_label(i18n.tr("common.source_skin"))
                .selected_text(app.retarget_source_skin_index.to_string())
                .show_ui(ui, |ui| {
                    for index in 0..source_skin_count {
                        changed |= ui
                            .selectable_value(
                                &mut app.retarget_source_skin_index,
                                index,
                                i18n.text("common.skin_n", &[("index", index.to_string())]),
                            )
                            .changed();
                    }
                });
            ComboBox::from_label(i18n.tr("common.target_skin"))
                .selected_text(app.retarget_target_skin_index.to_string())
                .show_ui(ui, |ui| {
                    for index in 0..target_skin_count {
                        changed |= ui
                            .selectable_value(
                                &mut app.retarget_target_skin_index,
                                index,
                                i18n.text("common.skin_n", &[("index", index.to_string())]),
                            )
                            .changed();
                    }
                });
            if changed {
                app.refresh_glb_retarget_mapping();
            }
        }
    });

    inspector::group(ui, i18n.tr("glb.retarget.options"), |ui| {
        ui.checkbox(&mut app.retarget_root_motion, i18n.tr("bvh.root_motion"));
        ui.checkbox(
            &mut app.retarget_normalize_initial_heading,
            i18n.tr("bvh.normalize_heading"),
        );
        let mut root_scale_changed = false;
        if let Some(mapping) = app.retarget_mapping.as_mut() {
            if let Some(root_motion) = mapping.root_motion.as_mut() {
                ui.horizontal(|ui| {
                    ui.label(i18n.tr("bvh.root_translation_scale"));
                    root_scale_changed = ui
                        .add(
                            DragValue::new(&mut root_motion.translation_scale)
                                .range(0.0001..=1000.0)
                                .speed(0.01),
                        )
                        .changed();
                });
            }
        }
        if root_scale_changed {
            app.refresh_glb_retarget_mapping();
        }
    });

    inspector::group(ui, i18n.tr("glb.retarget.mapping"), |ui| {
        if ui.button(i18n.tr("common.import_mapping")).clicked() {
            app.import_mapping();
        }
        if let Some(report) = app.retarget_validation.as_ref() {
            if report.is_valid() {
                ui.colored_label(theme::SUCCESS, i18n.tr("common.mapping_valid"));
            } else {
                ui.colored_label(theme::WARNING, i18n.tr("common.mapping_invalid"));
                for error in report.errors.iter().take(4) {
                    ui.colored_label(theme::ERROR, error);
                }
            }
        }
        if ui.button(i18n.tr("common.export_agent_prompt")).clicked() {
            app.export_glb_retarget_agent_prompt();
        }
    });

    inspector::group(ui, i18n.tr("glb.retarget.actions"), |ui| {
        ui.checkbox(
            &mut app.output_overwrite,
            i18n.tr("common.overwrite_outputs"),
        );
        if ui.button(i18n.tr("glb.retarget.preview")).clicked() {
            app.preview_glb_retarget();
        }
        if ui.button(i18n.tr("glb.retarget.export_glb")).clicked() {
            app.export_glb_retarget();
        }
    });

    if let Some(target) = app.glb_retarget_target.as_ref() {
        if let Ok(catalog) = target.export_catalog() {
            inspector::group_title(ui, i18n.tr("glb.export_selection"));
            glb_export_panel::render_selection_controls(
                ui,
                &i18n,
                target,
                &catalog,
                &mut app.glb_retarget_export_selection,
                false,
                false,
                false,
            );
            ui.add_space(8.0);
        }
    }
}
