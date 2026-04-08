use std::sync::Arc;

use serde::Deserialize;
use waybar_cffi::{
    gtk::{
        glib,
        prelude::{ButtonExt, ContainerExt, StyleContextExt, WidgetExt},
        Box as GtkBox, Button, Label, Orientation, ReliefStyle,
    },
    waybar_module, InitInfo, Module,
};
use waybar_dynamic_core::socket::socket_path;

mod ipc;
mod state;

use state::SharedState;

/// Configuration block from the Waybar JSON config.
///
/// Example:
/// ```json
/// "cffi/my-widgets": {
///     "module_path": "/path/to/libwaybar_dynamic.so",
///     "name": "my-widgets",
///     "spacing": 6
/// }
/// ```
#[derive(Deserialize)]
struct Config {
    /// Instance name — used to derive the socket path.
    /// Must match the `--name` flag passed to `waybar-dynamic-ctl`.
    /// Defaults to "waybar-dynamic".
    #[serde(default = "default_name")]
    name: String,

    /// Pixel spacing between child widgets. Defaults to 4.
    #[serde(default = "default_spacing")]
    spacing: i32,
}

fn default_name() -> String {
    "waybar-dynamic".to_string()
}

fn default_spacing() -> i32 {
    4
}

struct DynamicModule {
    // Kept alive for the module lifetime so state is not dropped.
    _state: SharedState,
}

impl Module for DynamicModule {
    type Config = Config;

    fn init(info: &InitInfo, config: Config) -> Self {
        let root = info.get_root_widget();
        let inner = GtkBox::new(Orientation::Horizontal, config.spacing);

        // Fixed widget name for CSS `#waybar-dynamic` selector.
        inner.set_widget_name("waybar-dynamic");
        // Instance name as CSS class for per-instance styling.
        inner.style_context().add_class(&config.name);

        root.add(&inner);
        root.show_all();

        let state = SharedState::new();

        let (tx, rx) = async_channel::unbounded::<()>();

        let rebuild_inner = inner.clone();
        let rebuild_state = state.clone();
        glib::MainContext::default().spawn_local(async move {
            while rx.recv().await.is_ok() {
                rebuild_ui(&rebuild_inner, &rebuild_state);
            }
        });

        let on_update: Arc<dyn Fn() + Send + Sync + 'static> = Arc::new(move || {
            let _ = tx.send_blocking(());
        });

        ipc::spawn_listener(socket_path(&config.name), state.clone(), on_update);

        DynamicModule { _state: state }
    }
}

/// Remove all child widgets from `inner` and rebuild from the current state snapshot.
///
/// Must only be called from the GTK main thread.
fn rebuild_ui(inner: &GtkBox, state: &SharedState) {
    for child in inner.children() {
        inner.remove(&child);
    }

    for spec in state.snapshot() {
        let button = Button::new();

        button.set_relief(ReliefStyle::None);

        if let Some(id) = &spec.id {
            button.set_widget_name(id.as_str());
        }

        let ctx = button.style_context();
        for class in &spec.classes {
            ctx.add_class(class.as_str());
        }

        if let Some(tip) = &spec.tooltip {
            button.set_tooltip_text(Some(tip.as_str()));
        }

        let label = Label::new(Some(&spec.label));
        button.add(&label);

        if let Some(cmd) = spec.on_click.clone() {
            button.connect_clicked(move |_| {
                run_command(&cmd);
            });
        }

        if spec.on_right_click.is_some() || spec.on_middle_click.is_some() {
            let right_cmd = spec.on_right_click.clone();
            let middle_cmd = spec.on_middle_click.clone();
            button.connect_button_press_event(move |_, event| {
                match event.button() {
                    3 => {
                        if let Some(cmd) = &right_cmd {
                            run_command(cmd);
                        }
                    }
                    2 => {
                        if let Some(cmd) = &middle_cmd {
                            run_command(cmd);
                        }
                    }
                    _ => {}
                }
                glib::Propagation::Proceed
            });
        }

        // Manual hover state management — CSS :hover is not reliable in CFFI modules.
        // Adds/removes the "hover" class so style.css can use selectors like
        // `button.active.hover` for combined state styling.
        button.connect_enter_notify_event(|btn, _| {
            btn.style_context().add_class("hover");
            glib::Propagation::Proceed
        });

        button.connect_leave_notify_event(|btn, _| {
            btn.style_context().remove_class("hover");
            glib::Propagation::Proceed
        });

        inner.add(&button);
        button.show_all();
    }

    inner.show();
}

/// Execute a shell command in the background, detached from the current process.
fn run_command(cmd: &str) {
    if let Err(e) = std::process::Command::new("sh")
        .arg("-c")
        .arg(cmd)
        .spawn()
    {
        eprintln!("waybar-dynamic: failed to run command {:?}: {}", cmd, e);
    }
}

waybar_module!(DynamicModule);
