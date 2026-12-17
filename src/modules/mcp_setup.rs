//! MCP launch configuration: resolve the stdio executable and its arguments.

use std::path::{Path, PathBuf};

const MCP_BINARY_NAME: &str = "aio-asset-normalizer-mcp";
const APPIMAGE_ARGUMENT: &str = "--mcp";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpLaunchSpec {
    pub command: PathBuf,
    pub args: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostPlatform {
    Windows,
    MacOs,
    Linux,
}

#[derive(Debug, Clone)]
pub struct RuntimePaths {
    pub platform: HostPlatform,
    pub current_exe: PathBuf,
    pub appimage: Option<PathBuf>,
    pub appdir: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpSetupError {
    CurrentExecutableUnavailable(String),
    CurrentExecutableNotAbsolute(PathBuf),
    AppImageRuntimeIncomplete,
    CurrentExecutableOutsideAppDir {
        executable: PathBuf,
        appdir: PathBuf,
    },
    PathNotAbsolute {
        kind: &'static str,
        path: PathBuf,
    },
    PathNotUtf8 {
        kind: &'static str,
    },
    ServerExecutableMissing(PathBuf),
    ServerExecutableNotRunnable(PathBuf),
}

impl std::fmt::Display for McpSetupError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CurrentExecutableUnavailable(error) => {
                write!(formatter, "Could not locate the application executable: {error}")
            }
            Self::CurrentExecutableNotAbsolute(path) => write!(
                formatter,
                "The application executable path is not absolute: {}",
                path.display()
            ),
            Self::AppImageRuntimeIncomplete => write!(
                formatter,
                "AppImage runtime paths are unavailable. Restart the application from its .AppImage file."
            ),
            Self::CurrentExecutableOutsideAppDir { executable, appdir } => write!(
                formatter,
                "The running executable is outside the reported AppImage directory ({}; {}). Restart the application from its .AppImage file.",
                executable.display(),
                appdir.display()
            ),
            Self::PathNotAbsolute { kind, path } => {
                write!(formatter, "The {kind} path is not absolute: {}", path.display())
            }
            Self::PathNotUtf8 { kind } => write!(
                formatter,
                "The {kind} path cannot be represented safely as text. Reinstall the application in a path representable by your AI client."
            ),
            Self::ServerExecutableMissing(path) => write!(
                formatter,
                "The MCP server executable is missing beside the application: {}. Reinstall the application package or place the matching MCP executable beside it.",
                path.display()
            ),
            Self::ServerExecutableNotRunnable(path) => write!(
                formatter,
                "The MCP server executable is not marked executable: {}. Restore its execute permission or reinstall the application package.",
                path.display()
            ),
        }
    }
}

impl std::error::Error for McpSetupError {}

impl McpLaunchSpec {
    /// Executable path as shown and copied in the UI. Detection rejects paths
    /// that are not UTF-8, so a resolved spec keeps its exact text here.
    pub fn command_text(&self) -> String {
        self.command.display().to_string()
    }

    /// Launch arguments joined for display and copying.
    pub fn arguments_text(&self) -> String {
        self.args.join(" ")
    }
}

pub fn detect_launch_spec() -> Result<McpLaunchSpec, McpSetupError> {
    let current_exe = std::env::current_exe()
        .map_err(|error| McpSetupError::CurrentExecutableUnavailable(error.to_string()))?;
    let platform = if cfg!(target_os = "windows") {
        HostPlatform::Windows
    } else if cfg!(target_os = "macos") {
        HostPlatform::MacOs
    } else {
        HostPlatform::Linux
    };
    let runtime = RuntimePaths {
        platform,
        current_exe,
        appimage: std::env::var_os("APPIMAGE").map(PathBuf::from),
        appdir: std::env::var_os("APPDIR").map(PathBuf::from),
    };
    resolve_launch_spec(&runtime)
}

pub fn resolve_launch_spec(runtime: &RuntimePaths) -> Result<McpLaunchSpec, McpSetupError> {
    if !runtime.current_exe.is_absolute() {
        return Err(McpSetupError::CurrentExecutableNotAbsolute(
            runtime.current_exe.clone(),
        ));
    }

    let (command, args) = if runtime.platform == HostPlatform::Linux
        && (runtime.appimage.is_some() || runtime.appdir.is_some())
    {
        let (Some(appimage), Some(appdir)) = (&runtime.appimage, &runtime.appdir) else {
            return Err(McpSetupError::AppImageRuntimeIncomplete);
        };
        if !runtime.current_exe.starts_with(appdir) {
            return Err(McpSetupError::CurrentExecutableOutsideAppDir {
                executable: runtime.current_exe.clone(),
                appdir: appdir.clone(),
            });
        }
        (appimage.clone(), vec![APPIMAGE_ARGUMENT.to_owned()])
    } else {
        let parent = runtime
            .current_exe
            .parent()
            .unwrap_or_else(|| Path::new("."));
        let executable_name = match runtime.platform {
            HostPlatform::Windows => format!("{MCP_BINARY_NAME}.exe"),
            HostPlatform::MacOs | HostPlatform::Linux => MCP_BINARY_NAME.to_owned(),
        };
        (parent.join(executable_name), Vec::new())
    };

    if !command.is_absolute() {
        return Err(McpSetupError::PathNotAbsolute {
            kind: "MCP server executable",
            path: command,
        });
    }
    if command.to_str().is_none() {
        return Err(McpSetupError::PathNotUtf8 {
            kind: "MCP server executable",
        });
    }
    if !command.is_file() {
        return Err(McpSetupError::ServerExecutableMissing(command));
    }
    if runtime.platform != HostPlatform::Windows && !is_executable(&command) {
        return Err(McpSetupError::ServerExecutableNotRunnable(command));
    }

    Ok(McpLaunchSpec { command, args })
}

fn is_executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(path)
            .map(|metadata| metadata.permissions().mode() & 0o111 != 0)
            .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;

    fn runtime(platform: HostPlatform, current_exe: PathBuf) -> RuntimePaths {
        RuntimePaths {
            platform,
            current_exe,
            appimage: None,
            appdir: None,
        }
    }

    fn make_executable(path: &Path) {
        fs::write(path, b"stub").unwrap();
        #[cfg(unix)]
        {
            let mut permissions = fs::metadata(path).unwrap().permissions();
            permissions.set_mode(0o755);
            fs::set_permissions(path, permissions).unwrap();
        }
    }

    #[test]
    fn resolves_platform_sibling_binary_names() {
        let directory = tempfile::tempdir().unwrap();
        let current_exe = directory.path().join("application");
        let windows = directory.path().join("aio-asset-normalizer-mcp.exe");
        let unix = directory.path().join(MCP_BINARY_NAME);
        make_executable(&windows);
        make_executable(&unix);

        for (platform, expected) in [
            (HostPlatform::Windows, windows),
            (HostPlatform::MacOs, unix.clone()),
            (HostPlatform::Linux, unix),
        ] {
            let spec = resolve_launch_spec(&runtime(platform, current_exe.clone())).unwrap();
            assert_eq!(spec.command, expected);
            assert!(spec.args.is_empty());
        }
    }

    #[test]
    fn appimage_uses_external_image_path_and_dispatch_argument() {
        let directory = tempfile::tempdir().unwrap();
        let appdir = directory.path().join("mounted image");
        let current_exe = appdir.join("usr/bin/aio-asset-normalizer");
        let appimage = directory.path().join("AIO Asset Normalizer.AppImage");
        fs::create_dir_all(current_exe.parent().unwrap()).unwrap();
        fs::write(&appimage, b"image").unwrap();
        make_executable(&appimage);
        let runtime = RuntimePaths {
            platform: HostPlatform::Linux,
            current_exe,
            appimage: Some(appimage.clone()),
            appdir: Some(appdir),
        };

        let spec = resolve_launch_spec(&runtime).unwrap();
        assert_eq!(spec.command, appimage);
        assert_eq!(spec.args, [APPIMAGE_ARGUMENT]);
    }

    #[test]
    fn rejects_incomplete_or_inconsistent_appimage_runtime_paths() {
        let directory = tempfile::tempdir().unwrap();
        let mut runtime = runtime(
            HostPlatform::Linux,
            directory.path().join("usr/bin/aio-asset-normalizer"),
        );
        runtime.appdir = Some(directory.path().to_path_buf());
        assert_eq!(
            resolve_launch_spec(&runtime).unwrap_err(),
            McpSetupError::AppImageRuntimeIncomplete
        );

        runtime.appdir = Some(directory.path().join("different-mount"));
        runtime.appimage = Some(directory.path().join("application.AppImage"));
        assert!(matches!(
            resolve_launch_spec(&runtime),
            Err(McpSetupError::CurrentExecutableOutsideAppDir { .. })
        ));
    }

    #[test]
    fn reports_missing_sibling_server() {
        let directory = tempfile::tempdir().unwrap();
        let error = resolve_launch_spec(&runtime(
            HostPlatform::MacOs,
            directory
                .path()
                .join("AIO.app/Contents/MacOS/aio-asset-normalizer"),
        ))
        .unwrap_err();
        assert!(matches!(error, McpSetupError::ServerExecutableMissing(_)));
    }

    #[test]
    fn launch_text_preserves_complex_paths_and_arguments() {
        let spec = McpLaunchSpec {
            command: PathBuf::from("/opt/AIO \"Tools\"/mødel\\```\\aio-asset-normalizer-mcp"),
            args: vec![APPIMAGE_ARGUMENT.to_owned()],
        };
        assert_eq!(
            spec.command_text(),
            "/opt/AIO \"Tools\"/mødel\\```\\aio-asset-normalizer-mcp"
        );
        assert_eq!(spec.arguments_text(), APPIMAGE_ARGUMENT);
    }

    #[test]
    fn rejects_a_server_without_execute_permission() {
        let directory = tempfile::tempdir().unwrap();
        let server = directory.path().join(MCP_BINARY_NAME);
        fs::write(&server, b"stub").unwrap();
        let error = resolve_launch_spec(&runtime(
            HostPlatform::Linux,
            directory.path().join("aio-asset-normalizer"),
        ))
        .unwrap_err();
        assert_eq!(error, McpSetupError::ServerExecutableNotRunnable(server));
    }

    #[cfg(unix)]
    #[test]
    fn rejects_paths_that_cannot_be_represented_as_utf8() {
        use std::os::unix::ffi::OsStringExt;

        let directory = tempfile::tempdir().unwrap();
        let invalid_component = std::ffi::OsString::from_vec(b"invalid-\xff".to_vec());
        let current_exe = directory.path().join(invalid_component).join("application");
        let error = resolve_launch_spec(&runtime(HostPlatform::Linux, current_exe)).unwrap_err();
        assert_eq!(
            error,
            McpSetupError::PathNotUtf8 {
                kind: "MCP server executable"
            }
        );
    }
}
