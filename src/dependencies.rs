//! Tool-dependency probing for `deepseek doctor`.
//!
//! Queries the host for external binaries tools may need, without spawning
//! them or performing side effects. Results are surfaced in `deepseek
//! doctor` so users know at a glance which tools will work and how to
//! install the missing ones.

use std::path::PathBuf;

/// Dependency status for one external tool or runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DepStatus {
    pub label: &'static str,
    pub found: bool,
    /// Absolute path to the resolved binary when `found`.
    pub path: Option<PathBuf>,
    /// Platform-aware install hint shown when `!found`.
    pub install_hint: &'static str,
}

impl DepStatus {
    fn missing(label: &'static str, install_hint: &'static str) -> Self {
        Self {
            label,
            found: false,
            path: None,
            install_hint,
        }
    }

    fn found_at(label: &'static str, path: PathBuf) -> Self {
        Self {
            label,
            found: true,
            path: Some(path),
            install_hint: "",
        }
    }
}

/// Probe for all known tool dependencies.
pub fn probe_all() -> Vec<DepStatus> {
    vec![
        resolve_python(),
        resolve_node(),
        resolve_tesseract(),
        resolve_pandoc(),
        resolve_pdftotext(),
    ]
}

/// Resolve the canonical `python3` interpreter for `code_execution`.
fn resolve_python() -> DepStatus {
    for name in &["python3", "python", "py"] {
        if let Some(path) = which(name) {
            return DepStatus::found_at(
                "Python interpreter (code_execution)",
                path,
            );
        }
    }
    DepStatus::missing(
        "Python interpreter (code_execution)",
        install_python_hint(),
    )
}

/// Resolve the canonical `node` runtime for `js_execution`.
pub fn resolve_node() -> DepStatus {
    if let Some(path) = which("node") {
        return DepStatus::found_at(
            "Node.js runtime (js_execution)",
            path,
        );
    }
    DepStatus::missing(
        "Node.js runtime (js_execution)",
        install_node_hint(),
    )
}

/// Resolve `tesseract` for `image_ocr`.
pub fn resolve_tesseract() -> DepStatus {
    if let Some(path) = which("tesseract") {
        return DepStatus::found_at("tesseract OCR (image_ocr)", path);
    }
    DepStatus::missing("tesseract OCR (image_ocr)", install_tesseract_hint())
}

/// Resolve `pandoc` for `pandoc_convert`.
pub fn resolve_pandoc() -> DepStatus {
    if let Some(path) = which("pandoc") {
        return DepStatus::found_at("pandoc (pandoc_convert)", path);
    }
    DepStatus::missing("pandoc (pandoc_convert)", install_pandoc_hint())
}

/// Resolve `pdftotext` for the opt-in external PDF path.
fn resolve_pdftotext() -> DepStatus {
    if let Some(path) = which("pdftotext") {
        return DepStatus::found_at("pdftotext – Poppler (optional PDF)", path);
    }
    DepStatus::missing(
        "pdftotext – Poppler (optional PDF)",
        install_pdftotext_hint(),
    )
}

// ---------------------------------------------------------------------------
// Cross-platform `which`-style lookup
// ---------------------------------------------------------------------------

/// Search every directory in `$PATH` for the named executable. Returns the
/// first match as an absolute path, or `None` when the binary is not found
/// or `$PATH` is unset.
fn which(name: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

// ---------------------------------------------------------------------------
// Platform-aware install hints
// ---------------------------------------------------------------------------

fn install_python_hint() -> &'static str {
    if cfg!(target_os = "macos") {
        "brew install python@3 || installer from python.org/downloads"
    } else if cfg!(target_os = "linux") {
        "apt install python3   (Debian/Ubuntu)\n\
         dnf install python3   (Fedora)\n\
         pacman -S python      (Arch)"
    } else if cfg!(target_os = "windows") {
        "winget install Python.Python.3.13   or download from python.org"
    } else {
        "install python3 via your package manager"
    }
}

fn install_node_hint() -> &'static str {
    if cfg!(target_os = "macos") {
        "brew install node"
    } else if cfg!(target_os = "linux") {
        "apt install nodejs   (Debian/Ubuntu)\n\
         dnf install nodejs   (Fedora)\n\
         pacman -S nodejs     (Arch)"
    } else if cfg!(target_os = "windows") {
        "winget install OpenJS.NodeJS"
    } else {
        "install node via your package manager"
    }
}

fn install_tesseract_hint() -> &'static str {
    if cfg!(target_os = "macos") {
        "brew install tesseract"
    } else if cfg!(target_os = "linux") {
        "apt install tesseract-ocr   (Debian/Ubuntu)\n\
         dnf install tesseract       (Fedora)\n\
         pacman -S tesseract         (Arch)"
    } else if cfg!(target_os = "windows") {
        "winget install UB-Mannheim.TesseractOCR"
    } else {
        "install tesseract via your package manager"
    }
}

fn install_pandoc_hint() -> &'static str {
    if cfg!(target_os = "macos") {
        "brew install pandoc"
    } else if cfg!(target_os = "linux") {
        "apt install pandoc   (Debian/Ubuntu)\n\
         dnf install pandoc   (Fedora)\n\
         pacman -S pandoc     (Arch)"
    } else if cfg!(target_os = "windows") {
        "winget install JohnMacFarlane.Pandoc"
    } else {
        "install pandoc via your package manager"
    }
}

fn install_pdftotext_hint() -> &'static str {
    if cfg!(target_os = "macos") {
        "brew install poppler"
    } else if cfg!(target_os = "linux") {
        "apt install poppler-utils   (Debian/Ubuntu)\n\
         dnf install poppler-utils   (Fedora)\n\
         pacman -S poppler           (Arch)"
    } else if cfg!(target_os = "windows") {
        "winget install  -- or see https://poppler.freedesktop.org"
    } else {
        "install poppler-utils via your package manager"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn which_finds_common_binaries() {
        // Every POSIX system has /bin/sh; Windows has cmd.exe in System32.
        // We only assert that the function doesn't panic.
        let result = which("sh");
        // On Windows this returns None; on Linux/macOS a path.
        assert!(result.is_none() || result.unwrap().is_absolute());
    }

    #[test]
    fn probe_all_returns_non_empty_vec() {
        let deps = probe_all();
        assert!(!deps.is_empty());
        for dep in &deps {
            assert!(!dep.label.is_empty());
            if dep.found {
                assert!(dep.path.is_some());
            } else {
                assert!(!dep.install_hint.is_empty());
            }
        }
    }

    #[test]
    fn each_dep_has_label_and_install_hint() {
        for dep in probe_all() {
            assert!(!dep.label.is_empty(), "dep missing label");
            if !dep.found {
                assert!(
                    !dep.install_hint.is_empty(),
                    "missing dep '{}' must have an install hint",
                    dep.label
                );
            }
        }
    }
}
