//! WinKIK's process boundary. Only the file manager handles file navigation.
//! Windows handles the original request when a module cannot be started.
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

pub const EXPLORER: &str = "winkik-explorer.exe";
static EMBEDDED: OnceLock<PathBuf> = OnceLock::new();

/// The release bundle unpacks its companion before starting the UI.
pub fn use_embedded_explorer(path: PathBuf) {
    assert!(path.is_absolute() && path.ends_with(EXPLORER));
    let _ = EMBEDDED.set(path);
}

fn companion(shell: &Path) -> PathBuf {
    EMBEDDED
        .get()
        .cloned()
        .unwrap_or_else(|| shell.with_file_name(EXPLORER))
}

#[derive(Clone, Copy, Debug)]
pub enum Browse<'a> {
    Home,
    Folder(&'a Path),
    Reveal(&'a Path),
}

fn command(shell: &Path, preferred: Option<&Path>, request: Browse<'_>) -> Option<Command> {
    let bundled = companion(shell);
    let program = preferred.unwrap_or(&bundled);
    // Never resolve a program against the working directory or PATH.
    if !program.is_absolute() || program == shell {
        return None;
    }
    let mut cmd = Command::new(program);
    match request {
        Browse::Home => {}
        Browse::Folder(path) => {
            if !path.is_absolute() {
                return None;
            }
            cmd.arg(path);
        }
        Browse::Reveal(path) => {
            if !path.is_absolute() {
                return None;
            }
            if program == bundled {
                cmd.arg("--select").arg(path);
            } else {
                // A third-party manager may not implement --select.
                cmd.arg(path.parent()?);
            }
        }
    }
    Some(cmd)
}

/// One independent child per request. A configured manager overrides the bundle.
pub fn browse(preferred: Option<&str>, request: Browse<'_>) -> bool {
    let Ok(shell) = std::env::current_exe() else {
        return false;
    };
    command(&shell, preferred.map(Path::new), request).is_some_and(|mut cmd| cmd.spawn().is_ok())
}

pub fn explorer_available() -> bool {
    std::env::current_exe().is_ok_and(|exe| companion(&exe).is_file())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;

    #[test]
    fn sibling_with_no_shell_flags() {
        let shell = std::env::current_exe().unwrap();
        let cmd = command(&shell, None, Browse::Home).unwrap();
        assert_eq!(cmd.get_program(), shell.with_file_name(EXPLORER));
        assert_eq!(cmd.get_args().count(), 0);
    }

    #[test]
    fn preserve_paths_and_reveal_selection() {
        let shell = std::env::current_exe().unwrap();
        let folder = shell.parent().unwrap().join("Мои файлы & фото");
        let file = folder.join("тест 1.zip");
        let args = |request| {
            command(&shell, None, request)
                .unwrap()
                .get_args()
                .map(OsStr::to_owned)
                .collect::<Vec<_>>()
        };
        assert_eq!(args(Browse::Folder(&folder)), [folder.as_os_str()]);
        assert_eq!(
            args(Browse::Reveal(&file)),
            [OsStr::new("--select"), file.as_os_str()]
        );
        #[cfg(windows)]
        for path in [r"C:\", r"\\server\share\Мои файлы\"] {
            assert_eq!(args(Browse::Folder(Path::new(path))), [OsStr::new(path)]);
        }
    }

    #[test]
    fn honor_override_without_passing_private_flags() {
        let shell = std::env::current_exe().unwrap();
        let other = shell.with_file_name("other.exe");
        let cmd = command(&shell, Some(&other), Browse::Reveal(&shell)).unwrap();
        assert_eq!(cmd.get_program(), other);
        assert_eq!(
            cmd.get_args().collect::<Vec<_>>(),
            [shell.parent().unwrap().as_os_str()]
        );
    }

    #[test]
    fn fall_back_on_invalid_targets_and_missing_manager() {
        let shell = std::env::current_exe().unwrap();
        assert!(command(&shell, None, Browse::Folder(Path::new("--desktop"))).is_none());
        assert!(command(&shell, Some(&shell), Browse::Home).is_none());
        assert!(!browse(Some("manager.exe"), Browse::Home));
        assert!(!browse(shell.join("missing.exe").to_str(), Browse::Home));
    }
}
