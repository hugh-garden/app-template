//! Launch on login through an XDG autostart entry.

use std::io;
use std::path::PathBuf;

const FILE: &str = concat!(env!("CARGO_PKG_NAME"), ".desktop");

fn path() -> Option<PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(config.join("autostart").join(FILE))
}

pub fn is_enabled() -> bool {
    path().is_some_and(|p| p.exists())
}

fn entry(name: &str, exe: &str) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName={name}\nExec=\"{exe}\"\nX-GNOME-Autostart-enabled=true\n"
    )
}

pub fn set(enabled: bool) -> io::Result<()> {
    let path = path().ok_or_else(|| io::Error::other("HOME isn't set"))?;
    if !enabled {
        return match std::fs::remove_file(&path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
    }
    let exe = std::env::current_exe()?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&path, entry(crate::APP_NAME, &exe.to_string_lossy()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_quotes_the_path() {
        let e = entry("My App", "/opt/my apps/my-app");
        assert!(e.contains("Exec=\"/opt/my apps/my-app\""));
        assert!(e.contains("Name=My App"));
    }
}
