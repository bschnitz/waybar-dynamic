use std::sync::{Arc, Mutex};

use waybar_dynamic_core::protocol::WidgetSpec;

/// Shared widget state, accessible from both the IPC listener and the GTK thread.
#[derive(Debug, Default, Clone)]
pub struct SharedState(pub Arc<Mutex<Vec<WidgetSpec>>>);

impl SharedState {
    pub fn new() -> Self {
        Self(Arc::new(Mutex::new(Vec::new())))
    }

    /// Replace the entire widget list.
    pub fn set_all(&self, widgets: Vec<WidgetSpec>) {
        *self.0.lock().unwrap() = widgets;
    }

    /// Apply a patch: upsert widgets by id, then remove by id.
    /// Widgets without an id in the upsert list are appended.
    pub fn patch(&self, upsert: Vec<WidgetSpec>, remove: Vec<String>) {
        let mut list = self.0.lock().unwrap();

        list.retain(|w| {
            w.id.as_deref()
                .map(|id| !remove.contains(&id.to_string()))
                .unwrap_or(true)
        });

        for spec in upsert {
            match &spec.id {
                Some(id) => {
                    if let Some(existing) =
                        list.iter_mut().find(|w| w.id.as_deref() == Some(id))
                    {
                        *existing = spec;
                    } else {
                        list.push(spec);
                    }
                }
                None => list.push(spec),
            }
        }
    }

    /// Clear all widgets.
    pub fn clear(&self) {
        self.0.lock().unwrap().clear();
    }

    /// Return a snapshot of the current widget list.
    pub fn snapshot(&self) -> Vec<WidgetSpec> {
        self.0.lock().unwrap().clone()
    }
}
