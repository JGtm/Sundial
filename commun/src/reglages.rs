//! The shared settings file: one `key = value` per line, keys prefixed by the
//! mod (`sundial_ralenti`). Section lines and comments are ignored, as the
//! native Settings menu does, since it writes the same file.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// How often the file's date is checked, in milliseconds.
const CHECK_EVERY: u64 = 2000;

/// The settings.ini the original Native Settings writes, found the way it does
/// (catalog.rs of its revision 4458554).
pub fn native_settings_file(larp_data: Option<OsString>, local: Option<OsString>, exe: &Path) -> PathBuf {
    larp_data
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .or_else(|| local.map(|p| PathBuf::from(p).join("larp").join("data")))
        .unwrap_or_else(|| exe.parent().and_then(Path::parent).unwrap_or(Path::new("")).join("data"))
        .join("7952987A")
        .join("settings.ini")
}

#[derive(Default)]
pub struct Reglages {
    values: BTreeMap<String, String>,
    stamp: Option<SystemTime>,
    next_check: u64,
    loaded: bool,
}

impl Reglages {
    /// Reads the file again if it changed. Returns true when the values changed.
    pub fn refresh(&mut self, path: &Path, now: u64) -> bool {
        if now < self.next_check {
            return false;
        }
        self.next_check = now + CHECK_EVERY;
        let stamp = std::fs::metadata(path).and_then(|m| m.modified()).ok();
        if self.loaded && stamp == self.stamp {
            return false;
        }
        self.loaded = true;
        self.stamp = stamp;
        let values = std::fs::read_to_string(path).map(|t| parse(&t)).unwrap_or_default();
        let changed = values != self.values;
        self.values = values;
        changed
    }

    /// Reads the file again at the next refresh, without waiting.
    pub fn read_soon(&mut self) {
        self.next_check = 0;
    }

    pub fn from_text(text: &str) -> Self {
        Self { values: parse(text), ..Self::default() }
    }

    /// These values, completed by the ones only `base` has.
    pub fn over(&self, base: &Self) -> Self {
        let mut values = base.values.clone();
        values.extend(self.values.clone());
        Self { values, ..Self::default() }
    }

    /// 1/0, oui/non, on/off, true/false. Anything else gives the default.
    pub fn bool(&self, key: &str, default: bool) -> bool {
        match self.values.get(key).map(|v| v.to_ascii_lowercase()).as_deref() {
            Some("1" | "oui" | "on" | "true") => true,
            Some("0" | "non" | "off" | "false") => false,
            _ => default,
        }
    }

    /// A number within min..=max, with a dot or a comma. Anything else gives the default.
    pub fn number(&self, key: &str, default: f32, min: f32, max: f32) -> f32 {
        self.values
            .get(key)
            .and_then(|v| v.replace(',', ".").parse::<f32>().ok())
            .filter(|n| n.is_finite() && (min..=max).contains(n))
            .unwrap_or(default)
    }
}

/// Gives `key` another value where the file already has it, and touches nothing
/// else. The file is replaced in one go, as Native Settings does, and left alone
/// if something else wrote it meanwhile. Returns true when it was written.
pub fn change(path: &Path, key: &str, value: &str) -> io::Result<bool> {
    let before = match std::fs::read_to_string(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        text => text?,
    };
    let after = with_value(&before, key, value);
    if after == before {
        return Ok(false);
    }
    let temporary = path.with_extension(format!("sundial-{}.tmp", std::process::id()));
    let written = std::fs::write(&temporary, after).and_then(|()| {
        if std::fs::read_to_string(path)? != before {
            return Err(io::Error::other("the settings file changed meanwhile"));
        }
        std::fs::rename(&temporary, path)
    });
    if written.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    written.map(|()| true)
}

fn with_value(text: &str, key: &str, value: &str) -> String {
    text.split_inclusive('\n')
        .map(|line| {
            let end = line.find([';', '#', '\r', '\n']).unwrap_or(line.len());
            let (pair, rest) = line.split_at(end);
            match pair.split_once('=') {
                Some((name, old)) if name.trim_start_matches('\u{feff}').trim().eq_ignore_ascii_case(key) => {
                    let old_value = old.trim();
                    if old_value == value {
                        return line.to_owned();
                    }
                    let spaces = &old[old.trim_end().len()..];
                    let before = if old.starts_with(' ') { " " } else { "" };
                    format!("{name}={before}{value}{}{rest}", if old_value.is_empty() { "" } else { spaces })
                }
                _ => line.to_owned(),
            }
        })
        .collect()
}

fn parse(text: &str) -> BTreeMap<String, String> {
    text.trim_start_matches('\u{feff}')
        .lines()
        .filter_map(|line| {
            let pair = line.split([';', '#']).next()?;
            let (key, value) = pair.split_once('=')?;
            let key = key.trim().to_ascii_lowercase();
            (!key.is_empty() && !key.starts_with('[')).then(|| (key, value.trim().to_owned()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_values_and_ignores_the_rest() {
        let r = Reglages::from_text(
            "\u{feff}; commentaire\n[sundial]\nsundial_ralenti = 2,5 ; plus lent\nsundial_pause=oui\nnimporte quoi\n",
        );
        assert_eq!(r.number("sundial_ralenti", 1.0, 1.0, 20.0), 2.5);
        assert!(r.bool("sundial_pause", false));
        assert!(r.bool("absent", true));
    }

    #[test]
    fn changes_one_value_and_keeps_the_rest() {
        let text = "\u{feff}; sundial_heure = 3\r\n[a]\r\nsundial_heure = 18.5 ; ici\r\nautre=2\r\nsundial_heures = 4";
        assert_eq!(
            with_value(text, "sundial_heure", "-1"),
            "\u{feff}; sundial_heure = 3\r\n[a]\r\nsundial_heure = -1 ; ici\r\nautre=2\r\nsundial_heures = 4"
        );
        assert_eq!(with_value("autre=2", "autre", "3"), "autre=3");
        assert_eq!(with_value("b = 1\n", "autre", "3"), "b = 1\n");
    }

    #[test]
    fn writes_the_file_only_when_the_value_changes() {
        let folder = std::env::temp_dir().join(format!("sundial-test-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("settings.ini");
        assert!(!change(&path, "a", "1").unwrap());
        assert!(!path.exists());
        std::fs::write(&path, "a = 2\nb = 3\n").unwrap();
        assert!(change(&path, "a", "1").unwrap());
        assert!(!change(&path, "a", "1").unwrap());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "a = 1\nb = 3\n");
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn the_first_file_wins_and_the_other_completes_it() {
        let r = Reglages::from_text("a = 2\n").over(&Reglages::from_text("a = 5\nb = 6\n"));
        assert_eq!((r.number("a", 1.0, 1.0, 9.0), r.number("b", 1.0, 1.0, 9.0)), (2.0, 6.0));
    }

    #[test]
    fn finds_the_file_of_native_settings() {
        let end = Path::new("7952987A").join("settings.ini");
        let exe = Path::new("jeu").join("bin").join("vodka.exe");
        let find = |a: Option<&str>, b: Option<&str>| native_settings_file(a.map(Into::into), b.map(Into::into), &exe);
        assert_eq!(find(Some("d"), Some("l")), Path::new("d").join(&end));
        assert_eq!(find(Some(""), Some("l")), Path::new("l").join("larp").join("data").join(&end));
        assert_eq!(find(None, None), Path::new("jeu").join("data").join(&end));
    }

    #[test]
    fn bad_values_keep_the_default() {
        let r = Reglages::from_text("a = 99\nb = peut-etre\nc = NaN\n");
        assert_eq!(r.number("a", 1.0, 1.0, 20.0), 1.0);
        assert!(!r.bool("b", false));
        assert_eq!(r.number("c", 3.0, 1.0, 20.0), 3.0);
    }
}
