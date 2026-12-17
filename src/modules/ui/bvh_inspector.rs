use crate::app::App;
use crate::app_bvh::BvhInspectorSection;
use crate::modules::bvh::SuggestionConfidence;
use crate::modules::ui::glb_export_panel;
use crate::modules::ui::inspector;
use crate::modules::ui::menu_bar::MenuAction;
use crate::modules::ui::skeleton_panel::{self, SkeletonPanelContext};
use crate::modules::ui::theme;
use egui_phosphor::regular::{BONE, EXPORT, LIST_BULLETS, SWAP, TARGET, WAVEFORM};
use three_d::egui::{ComboBox, DragValue, RichText};

const SECTIONS: [BvhInspectorSection; 6] = [
    BvhInspectorSection::Overview,
    BvhInspectorSection::Skeleton,
    BvhInspectorSection::Motion,
    BvhInspectorSection::Target,
    BvhInspectorSection::Retarget,
    BvhInspectorSection::Export,
];

const SECTION_ICONS: [&str; 6] = [LIST_BULLETS, BONE, WAVEFORM, TARGET, SWAP, EXPORT];

pub fn render(app: &mut App, ui: &mut three_d::egui::Ui) {
    let i18n = app.i18n.clone();
    let entries: Vec<inspector::NavEntry> = SECTIONS
        .iter()
        .zip(SECTION_ICONS)
        .map(|(section, icon)| {
            inspector::NavEntry::enabled(icon, i18n.tr(section_label_key(*section)).to_owned())
        })
        .collect();
    let selected = app.bvh_inspector_section;
    let selected_index = SECTIONS
        .iter()
        .position(|candidate| *candidate == selected)
        .unwrap_or(0);

    let clicked = inspector::show(
        ui,
        "bvh_inspector",
        &entries,
        selected_index,
        |ui| match selected {
            BvhInspectorSection::Overview => render_overview(app, ui),
            BvhInspectorSection::Skeleton => render_skeleton(app, ui),
            BvhInspectorSection::Motion => render_motion(app, ui),
            BvhInspectorSection::Target => render_target(app, ui),
            BvhInspectorSection::Retarget => render_retarget(app, ui),
            BvhInspectorSection::Export => render_export(app, ui),
        },
    );
    if let Some(index) = clicked {
        app.bvh_inspector_section = SECTIONS[index];
    }
}

fn section_label_key(section: BvhInspectorSection) -> &'static str {
    match section {
        BvhInspectorSection::Overview => "bvh.tab_overview",
        BvhInspectorSection::Skeleton => "bvh.tab_skeleton",
        BvhInspectorSection::Motion => "bvh.tab_motion",
        BvhInspectorSection::Target => "bvh.tab_target",
        BvhInspectorSection::Retarget => "bvh.tab_retarget",
        BvhInspectorSection::Export => "bvh.tab_export",
    }
}

fn render_overview(app: &mut App, ui: &mut three_d::egui::Ui) {
    let i18n = app.i18n.clone();
    inspector::detail_header(ui, i18n.tr("bvh.tab_overview"), None);
    let Some(document) = app.bvh.as_ref() else {
        inspector::hint(ui, i18n.tr("bvh.open_hint"));
        return;
    };
    if let Some(path) = app.bvh_path.as_ref() {
        ui.label(
            RichText::new(path.display().to_string())
                .monospace()
                .color(theme::TEXT_MUTED),
        );
        ui.add_space(8.0);
    }
    let rows = [
        (
            i18n.tr("bvh.joints").to_owned(),
            document.joints.len().to_string(),
        ),
        (
            i18n.tr("bvh.frames").to_owned(),
            document.frames.len().to_string(),
        ),
        (
            i18n.tr("bvh.frame_time").to_owned(),
            format!("{:.4}s", document.frame_time),
        ),
        (
            i18n.tr("bvh.duration").to_owned(),
            format!("{:.3}s", document.duration()),
        ),
    ];
    inspector::key_value_grid(ui, "bvh_summary_grid", &rows);
    ui.add_space(8.0);
    inspector::hint(ui, i18n.tr("bvh.timeline_hint"));
}

fn render_skeleton(app: &mut App, ui: &mut three_d::egui::Ui) {
    let i18n = app.i18n.clone();
    inspector::detail_header(ui, i18n.tr("skeleton.title"), None);
    ui.horizontal_wrapped(|ui| {
        ui.checkbox(
            &mut app.canvas.show_source_skeleton,
            i18n.tr("bvh.show_source_skeleton"),
        );
        ui.checkbox(
            &mut app.canvas.show_target_skeleton,
            i18n.tr("bvh.show_target_skeleton"),
        );
    });
    ui.add_space(6.0);
    skeleton_panel::render(
        app,
        ui,
        SkeletonPanelContext::Bvh {
            include_source_fit: true,
        },
    );
}

fn render_motion(app: &mut App, ui: &mut three_d::egui::Ui) {
    let i18n = app.i18n.clone();
    inspector::detail_header(
        ui,
        i18n.tr("bvh.tab_motion"),
        Some(i18n.tr("bvh.timeline_hint")),
    );
    if app.bvh.is_none() {
        inspector::hint(ui, i18n.tr("bvh.open_hint"));
        return;
    }
    inspector::group(ui, i18n.tr("bvh.key_reduction"), |ui| {
        ui.checkbox(&mut app.bvh_reduce_keys, i18n.tr("bvh.reduce_keys"));
        if app.bvh_reduce_keys {
            ui.horizontal(|ui| {
                ui.label(i18n.tr("bvh.key_tolerance"));
                ui.add(
                    DragValue::new(&mut app.bvh_key_tolerance)
                        .speed(0.0001)
                        .range(0.000001..=1.0),
                );
            });
        }
    });
    inspector::group(ui, i18n.tr("bvh.trim"), |ui| {
        ui.horizontal(|ui| {
            ui.label(i18n.tr("glb.start"));
            ui.add(DragValue::new(&mut app.bvh_trim_start).speed(0.01));
            ui.label(i18n.tr("glb.end"));
            ui.add(DragValue::new(&mut app.bvh_trim_end).speed(0.01));
        });
        if ui.button(i18n.tr("bvh.trim_apply")).clicked() {
            app.trim_bvh();
        }
    });
}

fn render_target(app: &mut App, ui: &mut three_d::egui::Ui) {
    let i18n = app.i18n.clone();
    inspector::detail_header(
        ui,
        i18n.tr("bvh.tab_target"),
        Some(i18n.tr("bvh.target_hint")),
    );
    inspector::group(ui, i18n.tr("bvh.target_glb"), |ui| {
        if ui.button(i18n.tr("common.choose_target_glb")).clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("GLB", &["glb"])
                .pick_file()
            {
                app.load_bvh_target(&path);
            }
        }
        if let Some(path) = &app.bvh_target_path {
            ui.label(
                RichText::new(path.display().to_string())
                    .monospace()
                    .color(theme::TEXT_MUTED),
            );
            if let Some(target) = app.bvh_target_glb.as_ref() {
                let summary = target.summary();
                ui.label(format!(
                    "{} {} / {} {}",
                    i18n.tr("glb.nodes"),
                    summary.nodes,
                    i18n.tr("glb.skins"),
                    summary.skins
                ));
            }
        } else {
            inspector::hint(ui, i18n.tr("bvh.no_target_glb"));
        }
        let target_skin_count = app
            .bvh_target_glb
            .as_ref()
            .map(|target| target.summary().skins)
            .unwrap_or(0);
        if target_skin_count > 0 {
            let mut skin_changed = false;
            ComboBox::from_label(i18n.tr("common.target_skin"))
                .selected_text(app.retarget_target_skin_index.to_string())
                .show_ui(ui, |ui| {
                    for index in 0..target_skin_count {
                        skin_changed |= ui
                            .selectable_value(
                                &mut app.retarget_target_skin_index,
                                index,
                                i18n.text("common.skin_n", &[("index", index.to_string())]),
                            )
                            .changed();
                    }
                });
            if skin_changed {
                app.bvh_export_selection.skin_index = Some(app.retarget_target_skin_index);
                app.refresh_retarget_plan();
                app.refresh_v2_retarget_mapping();
                app.needs_bvh_target_reload = true;
            }
        }
    });

    let mut axes_changed = false;
    inspector::group(ui, i18n.tr("bvh.axes_unit"), |ui| {
        ComboBox::from_label(i18n.tr("bvh.up_axis"))
            .selected_text(app.bvh_up_axis.clone())
            .show_ui(ui, |ui| {
                for axis in ["+X", "-X", "+Y", "-Y", "+Z", "-Z"] {
                    axes_changed |= ui
                        .selectable_value(&mut app.bvh_up_axis, axis.to_owned(), axis)
                        .changed();
                }
            });
        ComboBox::from_label(i18n.tr("bvh.forward_axis"))
            .selected_text(app.bvh_forward_axis.clone())
            .show_ui(ui, |ui| {
                for axis in ["+X", "-X", "+Y", "-Y", "+Z", "-Z"] {
                    axes_changed |= ui
                        .selectable_value(&mut app.bvh_forward_axis, axis.to_owned(), axis)
                        .changed();
                }
            });
        ComboBox::from_label(i18n.tr("bvh.unit"))
            .selected_text(app.bvh_unit.clone())
            .show_ui(ui, |ui| {
                for unit in ["m", "cm", "mm"] {
                    axes_changed |= ui
                        .selectable_value(&mut app.bvh_unit, unit.to_owned(), unit)
                        .changed();
                }
            });
        let unit_shortcut = app.bvh_unit.clone();
        let bvh_diagnostic = app
            .bvh
            .as_ref()
            .and_then(|document| app.bvh_span_diagnostic(document).ok());
        if let Some((raw_span, converted_span)) = bvh_diagnostic {
            inspector::hint(
                ui,
                &i18n.text(
                    "bvh.raw_span",
                    &[
                        ("raw", format!("{raw_span:.4}")),
                        ("converted", format!("{converted_span:.4}")),
                    ],
                ),
            );
            if !(0.05..=100.0).contains(&converted_span) {
                let hint = if converted_span < 0.05 {
                    i18n.tr("bvh.unit_hint_small")
                } else {
                    i18n.tr("bvh.unit_hint_large")
                };
                ui.colored_label(
                    theme::WARNING,
                    i18n.text(
                        "bvh.unit_warning",
                        &[
                            ("span", format!("{converted_span:.3}")),
                            ("hint", hint.to_owned()),
                        ],
                    ),
                );
            }
            ui.horizontal_wrapped(|ui| {
                for unit in ["m", "cm", "mm"] {
                    if ui
                        .button(i18n.text("bvh.use_unit", &[("unit", unit.to_owned())]))
                        .clicked()
                        && unit_shortcut != unit
                    {
                        app.set_bvh_unit_from_ui(unit);
                    }
                }
            });
        }
    });
    if axes_changed {
        let up_axis = app.bvh_up_axis.clone();
        let forward_axis = app.bvh_forward_axis.clone();
        let unit = app.bvh_unit.clone();
        if let Some(mapping) = app.retarget_mapping.as_mut() {
            if mapping.source.kind == crate::modules::retarget::SourceKind::Bvh {
                mapping.source.up_axis = up_axis;
                mapping.source.forward_axis = forward_axis;
                mapping.source.unit = unit;
            }
        }
        if let Some(mapping) = app.mapping.as_mut() {
            mapping.source.up_axis = app.bvh_up_axis.clone();
            mapping.source.forward_axis = app.bvh_forward_axis.clone();
            mapping.source.unit = app.bvh_unit.clone();
        }
        app.refresh_v2_retarget_mapping();
        app.needs_bvh_skeleton_reload = true;
        app.bvh_camera_focus_pending = true;
        app.needs_bvh_target_reload = true;
    }
}

fn render_retarget(app: &mut App, ui: &mut three_d::egui::Ui) {
    let i18n = app.i18n.clone();
    inspector::detail_header(ui, i18n.tr("bvh.tab_retarget"), None);

    inspector::group(ui, i18n.tr("bvh.retarget_options"), |ui| {
        if ui
            .checkbox(&mut app.retarget_root_motion, i18n.tr("bvh.root_motion"))
            .changed()
            || ui
                .checkbox(
                    &mut app.retarget_normalize_initial_heading,
                    i18n.tr("bvh.normalize_heading"),
                )
                .changed()
        {
            app.needs_bvh_target_reload = true;
        }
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
            app.refresh_v2_retarget_mapping();
            app.needs_bvh_target_reload = true;
        }
    });

    inspector::group(ui, i18n.tr("bvh.mapping"), |ui| {
        if let Some(path) = &app.mapping_path {
            ui.label(
                RichText::new(path.display().to_string())
                    .monospace()
                    .color(theme::TEXT_MUTED),
            );
        } else {
            inspector::hint(ui, i18n.tr("bvh.no_mapping"));
        }
        if let Some(plan) = app.retarget_plan.as_ref() {
            ui.label(format!(
                "{}: {}",
                i18n.tr("bvh.mapped"),
                plan.source_to_target.len()
            ));
            if !plan.unmapped_source_joints.is_empty() {
                ui.label(format!(
                    "{}: {}",
                    i18n.tr("bvh.unmapped"),
                    plan.unmapped_source_joints.join(", ")
                ));
            }
        }
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            if ui.button(i18n.tr("common.import_mapping")).clicked() {
                app.import_mapping();
            }
            if ui.button(i18n.tr("common.export_agent_prompt")).clicked() {
                app.export_retarget_agent_prompt();
            }
        });
    });

    if let Some(report) = app.retarget_validation.as_ref() {
        inspector::group(ui, i18n.tr("bvh.mapping_v2_validation"), |ui| {
            if report.is_valid() {
                ui.colored_label(theme::SUCCESS, i18n.tr("bvh.valid"));
            } else {
                ui.colored_label(theme::WARNING, i18n.tr("bvh.invalid"));
            }
            for error in report.errors.iter().take(6) {
                ui.colored_label(theme::ERROR, error);
            }
            for warning in report.warnings.iter().take(4) {
                ui.colored_label(
                    theme::WARNING,
                    i18n.text("common.warning_prefix", &[("message", warning.clone())]),
                );
            }
        });
    }

    if let (Some(document), Some(report)) = (app.bvh.as_ref(), app.mapping_report.as_ref()) {
        inspector::group(ui, i18n.tr("bvh.mapping_report"), |ui| {
            ui.label(format!(
                "{}: {:.1}%",
                i18n.tr("bvh.coverage"),
                report.coverage_percent(document.joints.len())
            ));
            if report.is_valid() {
                ui.colored_label(theme::SUCCESS, i18n.tr("bvh.mapping_valid"));
            } else {
                ui.colored_label(theme::WARNING, i18n.tr("bvh.mapping_invalid"));
            }
            for (label, values) in [
                (i18n.tr("bvh.unknown_source"), &report.unknown_source_joints),
                (i18n.tr("bvh.unknown_target"), &report.unknown_target_nodes),
                (
                    i18n.tr("bvh.duplicate_target"),
                    &report.duplicate_target_nodes,
                ),
            ] {
                if !values.is_empty() {
                    ui.label(format!("{label}: {}", values.join(", ")));
                }
            }
            if let Some(error) = report.contract_error.as_deref() {
                ui.label(error);
            }
        });
    }

    if !app.mapping_suggestions.is_empty() {
        inspector::group(ui, i18n.tr("bvh.suggestions"), |ui| {
            for suggestion in app.mapping_suggestions.iter().take(12) {
                let confidence = match suggestion.confidence {
                    SuggestionConfidence::Exact => i18n.tr("bvh.suggestion_exact"),
                    SuggestionConfidence::Normalized => i18n.tr("bvh.suggestion_normalized"),
                };
                ui.label(format!(
                    "{} → {} ({confidence})",
                    suggestion.source_joint, suggestion.target_node
                ));
            }
        });
    }
}

fn render_export(app: &mut App, ui: &mut three_d::egui::Ui) {
    let i18n = app.i18n.clone();
    inspector::detail_header(ui, i18n.tr("bvh.tab_export"), None);
    if app.bvh.is_none() {
        inspector::hint(ui, i18n.tr("bvh.open_hint"));
        return;
    }
    if let Some(target) = app.bvh_target_glb.as_ref() {
        if let Ok(catalog) = target.export_catalog() {
            inspector::group_title(ui, i18n.tr("glb.export_selection"));
            glb_export_panel::render_selection_controls(
                ui,
                &i18n,
                target,
                &catalog,
                &mut app.bvh_export_selection,
                false,
                false,
                false,
            );
            ui.add_space(8.0);
        }
    }
    ui.checkbox(
        &mut app.output_overwrite,
        i18n.tr("common.overwrite_outputs"),
    );
    ui.add_space(6.0);
    if ui.button(i18n.tr("menu.export")).clicked() {
        app.dispatch_action(&MenuAction::Export);
    }
    if app.task_busy {
        ui.label(i18n.tr("bvh.export_busy"));
    } else {
        ui.horizontal_wrapped(|ui| {
            if ui.button(i18n.tr("bvh.export_glb")).clicked() {
                app.dispatch_action(&MenuAction::ExportBvhGlb);
            }
            if ui.button(i18n.tr("bvh.export_clip")).clicked() {
                app.dispatch_action(&MenuAction::ExportBvhAnimationClip);
            }
        });
    }
}
