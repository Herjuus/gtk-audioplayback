use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SavedDevice {
    pub id: String,
    pub description: String,
}

/// Last used selection, stored in `$XDG_CONFIG_HOME/gtk-audioplayback/settings.json`.
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Settings {
    pub input: Option<SavedDevice>,
    /// `None` means the system default output.
    pub output: Option<SavedDevice>,
    /// Value for `PIPEWIRE_LATENCY`, e.g. `128/48000`. Empty means PipeWire's default.
    pub latency: String,
}

fn path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join("gtk-audioplayback").join("settings.json"))
}

impl Settings {
    pub fn load() -> Self {
        path()
            .and_then(|p| fs::read(p).ok())
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(path) = path() else { return };
        let result = path
            .parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|_| fs::write(&path, serde_json::to_vec_pretty(self).unwrap_or_default()));
        if let Err(e) = result {
            eprintln!("Failed to save settings to {}: {e}", path.display());
        }
    }
}

/// Validates a `PIPEWIRE_LATENCY` value (`<quantum>/<rate>`). Empty input means "default".
pub fn parse_latency(text: &str) -> Result<Option<String>, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let positive = |s: &str| s.parse::<u32>().is_ok_and(|n| n > 0);
    match text.split_once('/') {
        Some((quantum, rate)) if positive(quantum) && positive(rate) => Ok(Some(text.to_string())),
        _ => Err(format!("Latency must look like 128/48000 (got \"{text}\")")),
    }
}

#[cfg(test)]
mod tests {
    use super::parse_latency;

    #[test]
    fn latency_parsing() {
        assert_eq!(parse_latency(""), Ok(None));
        assert_eq!(parse_latency("  "), Ok(None));
        assert_eq!(parse_latency(" 128/48000 "), Ok(Some("128/48000".into())));
        for bad in [
            "128",
            "128/",
            "/48000",
            "0/48000",
            "128/0",
            "abc/48000",
            "128/48000/1",
        ] {
            assert!(parse_latency(bad).is_err(), "{bad} should be rejected");
        }
    }
}
