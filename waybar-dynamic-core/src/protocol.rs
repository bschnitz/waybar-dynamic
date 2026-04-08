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
