#![allow(dead_code)]

use anyhow::{Context, Result};
use directories::ProjectDirs;
use kdl::KdlDocument;
use std::fs;
use std::path::{Path, PathBuf};

use crate::config::MultiMonitorMode;

#[derive(Debug, Clone)]
pub struct ConchyKdlConfig {
    pub multi_monitor: MultiMonitorMode,
    pub screenshot_path: Option<String>,
    pub copy_to_clipboard_on_save: bool,
    pub ring_menu: bool,
    pub theme_name: Option<String>,
    pub default_tool: Option<String>,
    pub stroke_width: f64,
}

impl Default for ConchyKdlConfig {
    fn default() -> Self {
        Self {
            multi_monitor: MultiMonitorMode::Unified,
            screenshot_path: Some("~/Pictures/Screenshots/Screenshot_%Y-%m-%d_%H-%M-%S.png".into()),
            copy_to_clipboard_on_save: true,
            ring_menu: true,
            theme_name: Some("tokyo-night".into()),
            default_tool: Some("select".into()),
            stroke_width: 3.5,
        }
    }
}

pub fn defaults_kdl_path() -> PathBuf {
    let base = std::env::var_os("CONCHY_DEFAULTS_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/usr/share/conchy/defaults"));
    base.join("shot.kdl")
}

pub fn conchy_kdl_path() -> Result<PathBuf> {
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
        let p = PathBuf::from(xdg).join("conchy").join("shot.kdl");
        if p.exists() {
            return Ok(p);
        }
    }
    if let Some(dirs) = ProjectDirs::from("org", "conchy-os", "conchy") {
        let p = dirs.config_dir().join("shot.kdl");
        if p.exists() {
            return Ok(p);
        }
    }
    if let Some(dirs) = ProjectDirs::from("org", "conchy-os", "conchy-shot") {
        let p = dirs.config_dir().join("config.kdl");
        if p.exists() {
            return Ok(p);
        }
    }
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(xdg).join("conchy").join("shot.kdl"));
    }
    // Default fallback path
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    Ok(PathBuf::from(home).join(".config/conchy/shot.kdl"))
}

/// Merges `overlay` onto `base` at the KDL node level, preserving overlay comments.
pub fn merge_kdl_documents(base: &mut KdlDocument, overlay: &KdlDocument) {
    for o_node in overlay.nodes() {
        let name = o_node.name().value();
        if let Some(pos) = base.nodes().iter().position(|n| n.name().value() == name) {
            let b_node = &mut base.nodes_mut()[pos];
            let merge_children = b_node.entries().is_empty() && o_node.entries().is_empty();
            if merge_children {
                if let (Some(b_children), Some(o_children)) =
                    (b_node.children_mut(), o_node.children())
                {
                    merge_kdl_documents(b_children, o_children);
                    continue;
                }
            }
            *b_node = o_node.clone();
        } else {
            base.nodes_mut().push(o_node.clone());
        }
    }
}

impl ConchyKdlConfig {
    pub fn load_or_default() -> Self {
        Self::load_layered(&defaults_kdl_path(), &conchy_kdl_path().unwrap_or_default())
            .unwrap_or_default()
    }

    pub fn load_layered(defaults_path: &Path, user_path: &Path) -> Option<Self> {
        let has_defaults = defaults_path.is_file();
        let has_user = user_path.is_file();
        if !has_defaults && !has_user {
            return None;
        }

        let mut doc = KdlDocument::new();
        if has_defaults {
            if let Ok(content) = fs::read_to_string(defaults_path) {
                if let Ok(def_doc) = content.parse::<KdlDocument>() {
                    doc = def_doc;
                }
            }
        }
        if has_user {
            if let Ok(content) = fs::read_to_string(user_path) {
                if let Ok(user_doc) = content.parse::<KdlDocument>() {
                    merge_kdl_documents(&mut doc, &user_doc);
                }
            }
        }

        Some(Self::from_document(&doc))
    }

    pub fn parse_file(path: &Path) -> Result<Self> {
        let content = fs::read_to_string(path)
            .with_context(|| format!("failed to read KDL config from {}", path.display()))?;
        let doc: KdlDocument = content
            .parse()
            .with_context(|| format!("failed to parse KDL syntax in {}", path.display()))?;
        Ok(Self::from_document(&doc))
    }

    pub fn from_document(doc: &KdlDocument) -> Self {
        let mut config = Self::default();

        if let Some(node) = doc.get("multi-monitor") {
            if let Some(val) = node.entries().first().and_then(|e| e.value().as_string()) {
                config.multi_monitor = match val {
                    "per-output" | "isolated" => MultiMonitorMode::PerOutput,
                    _ => MultiMonitorMode::Unified,
                };
            }
        }

        if let Some(node) = doc.get("save-path") {
            if let Some(val) = node.entries().first().and_then(|e| e.value().as_string()) {
                config.screenshot_path = Some(val.to_string());
            }
        }

        if let Some(node) = doc.get("copy-to-clipboard-on-save") {
            if let Some(val) = node.entries().first().and_then(|e| e.value().as_bool()) {
                config.copy_to_clipboard_on_save = val;
            }
        }

        if let Some(node) = doc.get("ring-menu") {
            if let Some(val) = node.entries().first().and_then(|e| e.value().as_bool()) {
                config.ring_menu = val;
            }
        }

        if let Some(ui_node) = doc.get("ui") {
            if let Some(children) = ui_node.children() {
                if let Some(n) = children.get("ring-menu") {
                    if let Some(val) = n.entries().first().and_then(|e| e.value().as_bool()) {
                        config.ring_menu = val;
                    }
                }
                if let Some(n) = children.get("theme") {
                    if let Some(val) = n.entries().first().and_then(|e| e.value().as_string()) {
                        config.theme_name = Some(val.to_string());
                    }
                }
                if let Some(n) = children.get("default-tool") {
                    if let Some(val) = n.entries().first().and_then(|e| e.value().as_string()) {
                        config.default_tool = Some(val.to_string());
                    }
                }
                if let Some(n) = children.get("stroke-width") {
                    if let Some(val) = n.entries().first().and_then(|e| {
                        e.value()
                            .as_f64()
                            .or_else(|| e.value().as_i64().map(|i| i as f64))
                    }) {
                        config.stroke_width = val;
                    }
                }
            }
        }

        config
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layered_shot_defaults_merge_with_user_overrides() {
        let dir = std::env::temp_dir().join(format!("conchy-shot-layered-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let def = dir.join("defaults-shot.kdl");
        let usr = dir.join("user-shot.kdl");

        fs::write(
            &def,
            "multi-monitor \"per-output\"\nui {\n    ring-menu false\n    stroke-width 5.0\n    theme \"nord\"\n}\n",
        )
        .unwrap();
        fs::write(&usr, "ui {\n    stroke-width 2.5\n}\n").unwrap();

        let cfg = ConchyKdlConfig::load_layered(&def, &usr).unwrap();
        assert_eq!(cfg.multi_monitor, MultiMonitorMode::PerOutput);
        assert!(!cfg.ring_menu);
        assert_eq!(cfg.theme_name.as_deref(), Some("nord"));
        assert!((cfg.stroke_width - 2.5).abs() < f64::EPSILON);
        fs::remove_dir_all(&dir).unwrap();
    }
}
