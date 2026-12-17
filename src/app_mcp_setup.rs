use crate::app::App;
use crate::modules::mcp_setup::{self, McpLaunchSpec, McpSetupError};

/// State for the Connect AI page.
///
/// The state lives on [`App`] for the whole session so copy feedback survives
/// page switches; only the launch detection refreshes when the page is entered.
#[derive(Default)]
pub(crate) struct McpSetupState {
    launch: Option<Result<McpLaunchSpec, McpSetupError>>,
    copy_status: CopyStatus,
    clipboard: Option<arboard::Clipboard>,
}

/// Outcome of the last copy attempt. Failures stay structured so the panel
/// can translate the message with the active locale.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) enum CopyStatus {
    #[default]
    Idle,
    Copied,
    Failed(CopyFailure),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CopyFailure {
    /// The launch spec is unusable, so there is no path or argument to copy.
    Unavailable,
    /// The system clipboard could not be opened; `None` when the OS gave no
    /// error detail.
    ClipboardOpen(Option<String>),
    /// The copied text could not be written to the clipboard.
    ClipboardWrite(String),
}

impl McpSetupState {
    pub(crate) fn launch(&self) -> Option<&Result<McpLaunchSpec, McpSetupError>> {
        self.launch.as_ref()
    }

    pub(crate) fn copy_status(&self) -> &CopyStatus {
        &self.copy_status
    }

    /// Re-detect the MCP launch spec from the running installation.
    pub(crate) fn refresh(&mut self) {
        self.launch = Some(mcp_setup::detect_launch_spec());
        self.copy_status = CopyStatus::Idle;
    }

    pub(crate) fn copy_path(&mut self) {
        let value = self.launch().and_then(|launch| match launch {
            Ok(spec) => Some(spec.command_text()),
            Err(_) => None,
        });
        self.copy_value(value);
    }

    pub(crate) fn copy_arguments(&mut self) {
        let value = self.launch().and_then(|launch| match launch {
            Ok(spec) if !spec.args.is_empty() => Some(spec.arguments_text()),
            _ => None,
        });
        self.copy_value(value);
    }

    fn copy_value(&mut self, value: Option<String>) {
        let Some(value) = value else {
            self.copy_status = CopyStatus::Failed(CopyFailure::Unavailable);
            return;
        };
        if self.clipboard.is_none() {
            match arboard::Clipboard::new() {
                Ok(clipboard) => self.clipboard = Some(clipboard),
                Err(error) => {
                    self.copy_status =
                        CopyStatus::Failed(CopyFailure::ClipboardOpen(Some(error.to_string())));
                    return;
                }
            }
        }
        let Some(clipboard) = self.clipboard.as_mut() else {
            self.copy_status = CopyStatus::Failed(CopyFailure::ClipboardOpen(None));
            return;
        };
        self.copy_status = match clipboard.set_text(value) {
            Ok(()) => CopyStatus::Copied,
            Err(error) => CopyStatus::Failed(CopyFailure::ClipboardWrite(error.to_string())),
        };
    }
}

impl App {
    /// Refresh the MCP detection when the Connect AI page becomes active,
    /// mirroring the previous refresh-per-dialog-open behavior.
    pub(crate) fn enter_connect_ai_page(&mut self) {
        self.mcp_setup.refresh();
    }
}
