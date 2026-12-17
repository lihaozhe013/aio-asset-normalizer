//! Central-panel content for the Connect AI page: the resolved MCP server
//! path, its stdio arguments, and GUI bridge diagnostics.

use crate::app::App;
use crate::app_mcp_setup::{CopyFailure, CopyStatus};
use crate::modules::ui::theme;
use three_d::egui::{self, RichText, ScrollArea, TextWrapMode};

/// Maximum content width; the page reads best as a single narrow column.
const CONTENT_WIDTH: f32 = 640.0;

pub fn render(app: &mut App, ui: &mut three_d::egui::Ui) {
    let runtime_status = app.automation_status();
    let mut stop_task_requested = false;
    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // Pad the column away from the panel edges; the central panel is
            // frameless, so without this the content hugs the left edge.
            egui::Frame::NONE
                .inner_margin(egui::Margin::symmetric(24, 16))
                .show(ui, |ui| {
                    ui.set_max_width(ui.available_width().min(CONTENT_WIDTH));
                    ui.heading(app.i18n.tr("page.connect_ai"));
                    ui.label(app.i18n.tr("connect_ai.hint"));
                    ui.add_space(8.0);
                    render_contents(app, runtime_status.as_ref(), &mut stop_task_requested, ui);
                });
        });
    if stop_task_requested {
        app.cancel_active_automation_job();
    }
}

fn render_contents(
    app: &mut App,
    runtime_status: Option<&(String, Option<String>, bool)>,
    stop_task_requested: &mut bool,
    ui: &mut three_d::egui::Ui,
) {
    let state = &mut app.mcp_setup;

    // The launch result is cloned so the Refresh button can re-run the
    // detection while the page still displays the previous result.
    let launch = state.launch().cloned();
    match launch {
        Some(Ok(spec)) => {
            ui.horizontal(|ui| {
                ui.colored_label(theme::SUCCESS, app.i18n.tr("connect_ai.ready"));
                if ui.button(app.i18n.tr("connect_ai.refresh")).clicked() {
                    state.refresh();
                }
            });
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                ui.label(app.i18n.tr("connect_ai.server_path"));
                if ui.button(app.i18n.tr("connect_ai.copy")).clicked() {
                    state.copy_path();
                }
            });
            copyable_value(ui, &spec.command_text());

            if !spec.args.is_empty() {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(app.i18n.tr("connect_ai.stdio_arguments"));
                    if ui.button(app.i18n.tr("connect_ai.copy")).clicked() {
                        state.copy_arguments();
                    }
                });
                copyable_value(ui, &spec.arguments_text());
            }
        }
        Some(Err(error)) => {
            ui.horizontal(|ui| {
                ui.colored_label(theme::ERROR, app.i18n.tr("connect_ai.unavailable"));
                if ui.button(app.i18n.tr("connect_ai.refresh")).clicked() {
                    state.refresh();
                }
            });
            ui.label(error.to_string());
        }
        None => {
            ui.label(app.i18n.tr("connect_ai.path_unchecked"));
            if ui.button(app.i18n.tr("connect_ai.refresh")).clicked() {
                state.refresh();
            }
        }
    }

    match state.copy_status() {
        CopyStatus::Idle => {}
        CopyStatus::Copied => {
            ui.add_space(6.0);
            ui.colored_label(theme::SUCCESS, app.i18n.tr("connect_ai.copied"));
        }
        CopyStatus::Failed(failure) => {
            ui.add_space(6.0);
            ui.colored_label(theme::ERROR, copy_failure_text(&app.i18n, failure));
        }
    }

    ui.add_space(12.0);
    egui::CollapsingHeader::new(app.i18n.tr("connect_ai.diagnostics"))
        .default_open(false)
        .show(ui, |ui| {
            match runtime_status {
                Some((session, task, recently_active)) => {
                    ui.label(
                        app.i18n
                            .text("connect_ai.gui_session", &[("session", session.clone())]),
                    );
                    ui.label(if *recently_active {
                        app.i18n.tr("connect_ai.recent_request")
                    } else {
                        app.i18n.tr("connect_ai.waiting_request")
                    });
                    if let Some(task) = task {
                        ui.label(
                            app.i18n
                                .text("connect_ai.active_task", &[("task", task.clone())]),
                        );
                        if ui.button(app.i18n.tr("connect_ai.stop_task")).clicked() {
                            *stop_task_requested = true;
                        }
                    }
                }
                None => {
                    ui.label(app.i18n.tr("connect_ai.no_session"));
                }
            }
            ui.small(app.i18n.tr("connect_ai.diagnostics_note"));
        });
}

fn copy_failure_text(i18n: &crate::modules::i18n::I18n, failure: &CopyFailure) -> String {
    match failure {
        CopyFailure::Unavailable => i18n.tr("connect_ai.copy_failed_unavailable").to_owned(),
        CopyFailure::ClipboardOpen(None) => i18n.tr("connect_ai.copy_failed_clipboard").to_owned(),
        CopyFailure::ClipboardOpen(Some(error)) => i18n.text(
            "connect_ai.copy_failed_clipboard_with_error",
            &[("error", error.clone())],
        ),
        CopyFailure::ClipboardWrite(error) => i18n.text(
            "connect_ai.copy_failed_clipboard_write",
            &[("error", error.clone())],
        ),
    }
}

fn copyable_value(ui: &mut three_d::egui::Ui, value: &str) {
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.add(
            egui::Label::new(RichText::new(value).monospace())
                .selectable(true)
                .wrap_mode(TextWrapMode::Wrap),
        );
    });
}
