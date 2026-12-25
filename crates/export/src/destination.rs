//! Portable output-name checks and native no-replace publication.

use std::collections::HashSet;

use crate::ExportError;

// Deliberately conservative: reject case aliases even on case-sensitive filesystems.
// Uppercase expansion also catches common aliases such as Straße / STRASSE.
// This is a portability check, not full Unicode normalization.
fn name_key(name: &str) -> String {
    name.to_uppercase().to_lowercase()
}

fn validate_segment(segment: &str, full_name: &str) -> Result<(), ExportError> {
    let stem = segment
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ["COM", "LPT"].iter().any(|&prefix| {
            stem.strip_prefix(prefix).is_some_and(|n| {
                matches!(n, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9")
            })
        });
    if segment.is_empty()
        || matches!(segment, "." | "..")
        || segment.ends_with(['.', ' '])
        || segment.len() > 255
        || segment.encode_utf16().count() > 255
        || reserved
        || segment.chars().any(|c| {
            c.is_control() || matches!(c, '/' | '\\' | ':' | '<' | '>' | '"' | '|' | '?' | '*')
        })
    {
        return Err(ExportError::UnsafeOutput(full_name.to_string()));
    }
    Ok(())
}

pub(super) fn validate_names(names: &[String]) -> Result<(), ExportError> {
    let mut seen = HashSet::new();
    for name in names {
        if name.is_empty() || name.starts_with('/') || name.ends_with('/') {
            return Err(ExportError::UnsafeOutput(name.clone()));
        }
        for segment in name.split('/') {
            validate_segment(segment, name)?;
        }
        if !seen.insert(name_key(name)) {
            return Err(ExportError::DuplicateOutput(name.clone()));
        }
    }
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn preflight_directory(
    dir: &std::path::Path,
    names: &[String],
) -> Result<(), ExportError> {
    use std::collections::HashMap;
    let mut by_parent: HashMap<std::path::PathBuf, HashSet<String>> = HashMap::new();
    for name in names {
        let rel = std::path::Path::new(name);
        let parent = match rel.parent() {
            Some(p) if !p.as_os_str().is_empty() => dir.join(p),
            _ => dir.to_path_buf(),
        };
        let Some(leaf) = rel.file_name().and_then(|n| n.to_str()) else {
            return Err(ExportError::UnsafeOutput(name.clone()));
        };
        by_parent.entry(parent).or_default().insert(name_key(leaf));
    }
    for (folder, planned) in by_parent {
        let entries = match std::fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(ExportError::Folder(folder, e)),
        };
        for entry in entries {
            let entry = entry.map_err(|e| ExportError::Folder(folder.clone(), e))?;
            // Directory entries include directories and dangling symlinks, unlike Path::exists.
            if entry
                .file_name()
                .to_str()
                .is_some_and(|name| planned.contains(&name_key(name)))
            {
                return Err(ExportError::ExistingOutput(entry.path()));
            }
        }
    }
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn stage_output(
    dir: &std::path::Path,
    bytes: &[u8],
) -> std::io::Result<tempfile::NamedTempFile> {
    use std::io::Write;

    let mut staged = tempfile::Builder::new()
        .prefix(".subcraft-export-")
        .suffix(".tmp")
        .tempfile_in(dir)?;
    staged.write_all(bytes)?;
    staged.as_file().sync_all()?;
    Ok(staged)
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn publish_output(
    staged: tempfile::NamedTempFile,
    destination: &std::path::Path,
) -> Result<(), ExportError> {
    // Preflight alone is racy. persist_noclobber also refuses a destination created
    // afterwards. On failure its returned NamedTempFile is dropped and cleaned up.
    // Some filesystems use link/unlink: a crash can leave a second temporary link.
    staged
        .persist_noclobber(destination)
        .map(|_| ())
        .map_err(|e| ExportError::Write(destination.to_path_buf(), e.error.to_string()))
}
