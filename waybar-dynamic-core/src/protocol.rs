use serde::{Deserialize, Serialize};

/// A single widget to be displayed in the bar.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetSpec {
    /// Widget identity — required for `patch` operations, optional for `set_all`.
    pub id: Option<String>,
    /// Text label to display.
    pub label: String,
    /// CSS classes to apply to the GTK widget.
    #[serde(default)]
    pub classes: Vec<String>,
    /// Optional tooltip text.
    pub tooltip: Option<String>,
    /// Shell command to run on left click.
    pub on_click: Option<String>,
    /// Shell command to run on right click.
    pub on_right_click: Option<String>,
    /// Shell command to run on middle click.
    pub on_middle_click: Option<String>,
}

/// A message sent from the CLI to the module over the Unix socket.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum IpcMessage {
    /// Replace the entire widget list atomically.
    SetAll { widgets: Vec<WidgetSpec> },
    /// Atomically upsert and/or remove specific widgets by id.
    /// Both fields are optional — sending an empty patch is a no-op.
    Patch {
        #[serde(default)]
        upsert: Vec<WidgetSpec>,
        #[serde(default)]
        remove: Vec<String>,
    },
    /// Remove all widgets.
    Clear,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn widget(id: &str, label: &str) -> WidgetSpec {
        WidgetSpec {
            id: Some(id.to_string()),
            label: label.to_string(),
            classes: vec![],
            tooltip: None,
            on_click: None,
            on_right_click: None,
            on_middle_click: None,
        }
    }

    #[test]
    fn set_all_roundtrip() {
        let msg = IpcMessage::SetAll {
            widgets: vec![widget("ws-1", "1"), widget("ws-2", "2")],
        };
        let json = serde_json::to_string(&msg).unwrap();
        let parsed: IpcMessage = serde_json::from_str(&json).unwrap();
        match parsed {
            IpcMessage::SetAll { widgets } => {
                assert_eq!(widgets.len(), 2);
                assert_eq!(widgets[0].label, "1");
            }
            _ => panic!("expected SetAll"),
        }
    }

    #[test]
    fn clear_roundtrip() {
        let json = r#"{"op": "clear"}"#;
        let parsed: IpcMessage = serde_json::from_str(json).unwrap();
        assert!(matches!(parsed, IpcMessage::Clear));
    }

    #[test]
    fn patch_defaults_to_empty() {
        let json = r#"{"op": "patch"}"#;
        let parsed: IpcMessage = serde_json::from_str(json).unwrap();
        match parsed {
            IpcMessage::Patch { upsert, remove } => {
                assert!(upsert.is_empty());
                assert!(remove.is_empty());
            }
            _ => panic!("expected Patch"),
        }
    }

    #[test]
    fn widget_classes_default_to_empty() {
        let json = r#"{"label": "test"}"#;
        let w: WidgetSpec = serde_json::from_str(json).unwrap();
        assert!(w.classes.is_empty());
        assert!(w.id.is_none());
    }

    #[test]
    fn set_all_from_real_json() {
        let json = r#"{"op": "set_all", "widgets": [
            {"id": "ws-1", "label": "1", "classes": ["focused", "urgent"]},
            {"id": "ws-2", "label": "2"}
        ]}"#;
        let parsed: IpcMessage = serde_json::from_str(json).unwrap();
        match parsed {
            IpcMessage::SetAll { widgets } => {
                assert_eq!(widgets.len(), 2);
                assert_eq!(widgets[0].classes, vec!["focused", "urgent"]);
                assert!(widgets[1].classes.is_empty());
            }
            _ => panic!("expected SetAll"),
        }
    }

    #[test]
    fn invalid_op_rejected() {
        let json = r#"{"op": "invalid"}"#;
        assert!(serde_json::from_str::<IpcMessage>(json).is_err());
    }
}
