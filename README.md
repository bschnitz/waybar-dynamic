# waybar-dynamic

A Waybar CFFI module written in Rust that allows you to dynamically populate a
section of your Waybar with labelled, clickable widgets — controlled in real
time from any external process via a Unix Domain Socket.

Each widget can carry arbitrary CSS classes and an optional id, so you have the
same styling flexibility as Waybar's built-in modules. Widgets can be replaced
all at once or patched individually without restarting Waybar.

![Example Screenshot](screenshot-1.png)

---

## Table of Contents

- [Features](#features)
- [Requirements](#requirements)
- [Building](#building)
- [Installation](#installation)
- [Waybar Configuration](#waybar-configuration)
- [CSS Styling](#css-styling)
- [IPC Protocol](#ipc-protocol)
- [CLI Reference](#cli-reference)
- [Examples](#examples)
- [Multiple Instances](#multiple-instances)
- [Troubleshooting](#troubleshooting)

---

## Features

- Dynamically add, update, and remove widgets at runtime
- Full CSS styling via Waybar's `style.css` — classes, ids, hover states
- Left, right, and middle click handlers per widget (shell commands)
- Multiple independent instances on the same bar
- Lightweight: no background daemon required, the module is loaded directly by Waybar

---

## Requirements

**Runtime:**
- Waybar ≥ 0.12.0 (with CFFI support)
- GTK 3

**Build:**
- Rust toolchain (edition 2024, stable)
- GTK 3 development headers (`libgtk-3-dev` on Debian/Ubuntu, `gtk3` on Arch)

---

## Building

```sh
git clone https://github.com/AriaSeitia/waybar-dynamic
cd waybar-dynamic
cargo build --release
```

This produces two artifacts:

| File | Purpose |
|---|---|
| `target/release/libwaybar_dynamic.so` | The Waybar CFFI module |
| `target/release/waybar-dynamic-ctl` | The CLI control tool |

---

## Installation

### From a local clone (recommended)

```sh
# Install the CLI tool (includes the install subcommand)
cargo install --path waybar-dynamic-ctl

# Build and install the .so to ~/.config/waybar/modules/
waybar-dynamic-ctl install
```

### From crates.io (once published)

```sh
cargo install waybar-dynamic-ctl
```

Then clone the repo and run the install command to build the `.so`:

```sh
git clone https://github.com/AriaSeitia/waybar-dynamic
cd waybar-dynamic
waybar-dynamic-ctl install
```

### Manual

```sh
cargo build --release
mkdir -p ~/.config/waybar/modules
cp target/release/libwaybar_dynamic.so ~/.config/waybar/modules/
cp target/release/waybar-dynamic-ctl ~/.local/bin/
```

You can pass a custom destination to `install`:

```sh
waybar-dynamic-ctl install /usr/lib/waybar/modules/
```

---

## Waybar Configuration

Add the module to your `~/.config/waybar/config.jsonc`:

```jsonc
{
    "modules-left": ["cffi/waybar_dynamic"],

    "cffi/waybar_dynamic": {
        // Path to the compiled shared library
        "module_path": "/home/user/.config/waybar/modules/libwaybar_dynamic.so",

        // Instance name — determines the socket path and CSS class.
        // Must only contain alphanumeric characters and underscores.
        // Default: "waybar-dynamic"
        "name": "waybar_dynamic",

        // Pixel spacing between widgets. Default: 4
        // Set to 0 and control spacing entirely via CSS for more flexibility.
        "spacing": 0
    }
}
```

> **Note on naming:** Waybar requires that the key in the config object matches
> the module name in `modules-left` exactly, including underscores and hyphens.
> Using underscores everywhere (`cffi/waybar_dynamic`) is recommended to avoid
> confusion.

The module opens a Unix Domain Socket at:

```
$XDG_RUNTIME_DIR/waybar-dynamic-<name>.sock
```

For the default name `waybar_dynamic` this is typically:

```
/run/user/1000/waybar-dynamic-waybar_dynamic.sock
```

---

## CSS Styling

The module creates a `GtkBox` container with:

- **Widget name** `waybar-dynamic` → selectable via `#waybar-dynamic`
- **CSS class** equal to the configured `name` → selectable via `.waybar_dynamic`

Each widget inside is a `GtkLabel` wrapped in a `GtkEventBox`. The EventBox
handles mouse events without any built-in visual effects — exactly like
Waybar's own `ALabel`-based modules (e.g. pulseaudio, clock). Labels accept:

- A **widget name** from the `id` field → selectable via `#ws-1`
- Arbitrary **CSS classes** from the `classes` array → selectable via `.active`, `.urgent`, etc.
- A synthesized **`.hover` class** added/removed on mouse enter/leave

### Selector Reference

| Selector | Targets |
|---|---|
| `#waybar-dynamic` | The outer container of any instance |
| `.waybar_dynamic` | The outer container of the instance named `waybar_dynamic` |
| `#waybar-dynamic label` | All labels in any instance |
| `#waybar-dynamic label.active` | Labels with the `active` class |
| `#waybar-dynamic label.active.hover` | Active labels while hovered |
| `#waybar-dynamic #ws-1` | The label with id `ws-1` |
| `.waybar_dynamic #ws-1` | Same, but scoped to the named instance |

### Example style.css

```css
/* ── Base label style ───────────────────────────────────────── */
#waybar-dynamic label {
    margin: 2px 1px;
    padding: 0 8px;
    border-radius: 4px;
    background: transparent;
    color: #cdd6f4;
    font-size: 13px;
}

/* ── States ─────────────────────────────────────────────────── */
#waybar-dynamic label.active {
    background: #3584e4;
    color: #ffffff;
}

#waybar-dynamic label.focused {
    background: #1e66f5;
    color: #ffffff;
    font-weight: bold;
}

#waybar-dynamic label.urgent {
    background: #e01b24;
    color: #ffffff;
    animation: blink 1s linear infinite;
}

#waybar-dynamic label.inactive {
    color: #6c7086;
}

/* ── Hover ──────────────────────────────────────────────────── */
#waybar-dynamic label.hover {
    background: rgba(255, 255, 255, 0.08);
}

#waybar-dynamic label.active.hover {
    background: #5b9bf0;
}

#waybar-dynamic label.urgent.hover {
    background: #ff4444;
}

#waybar-dynamic label.focused.hover {
    background: #4a7ffa;
}

/* ── Specific widget ids ────────────────────────────────────── */
#ws-1 {
    color: #f9f06b;
}

/* ── Animations ─────────────────────────────────────────────── */
@keyframes blink {
    to { background: transparent; color: #e01b24; }
}
```

To see all these styles at once, send this command after starting Waybar:

```sh
waybar-dynamic-ctl --name waybar_dynamic send '{
    "op": "set_all",
    "widgets": [
        {
            "id": "ws-1",
            "label": "1: code",
            "classes": ["active"],
            "tooltip": "active — blue background, yellow label via #ws-1",
            "on_click": "notify-send clicked code"
        },
        {
            "id": "ws-2",
            "label": "2: web",
            "classes": ["focused"],
            "tooltip": "focused — darker blue, bold",
            "on_click": "notify-send clicked web"
        },
        {
            "id": "ws-3",
            "label": "3: mail",
            "classes": ["urgent"],
            "tooltip": "urgent — red, blinking animation",
            "on_click": "notify-send clicked mail"
        },
        {
            "id": "ws-4",
            "label": "4: music",
            "classes": ["inactive"],
            "tooltip": "inactive — dimmed label",
            "on_click": "notify-send clicked music"
        },
        {
            "id": "ws-5",
            "label": "5: misc",
            "classes": [],
            "tooltip": "no class — default style, hover to see .hover",
            "on_click": "notify-send clicked misc"
        }
    ]
}'
```

Hover over each label to see the `.hover` variants. The `ws-1` label
additionally demonstrates the `#ws-1` id selector (yellow text).

---

## IPC Protocol

The module listens for newline-delimited JSON messages on its Unix socket.
The `waybar-dynamic-ctl` tool automatically compacts multi-line JSON to a
single line before sending, so pretty-printed JSON in scripts is fine.

There are three operations:

### `set_all` — Replace all widgets

Atomically replaces the entire widget list. The bar is redrawn once.

```json
{
    "op": "set_all",
    "widgets": [ <WidgetSpec>, ... ]
}
```

### `patch` — Update specific widgets

Atomically upserts and/or removes widgets by id. Both `upsert` and `remove`
are optional — you can use either or both in a single message.

```json
{
    "op": "patch",
    "upsert": [ <WidgetSpec>, ... ],
    "remove": [ "id1", "id2" ]
}
```

Upsert semantics: if a widget with the given `id` already exists it is updated
in place; otherwise it is appended at the end.

### `clear` — Remove all widgets

```json
{ "op": "clear" }
```

---

### WidgetSpec

| Field | Type | Required | Description |
|---|---|---|---|
| `id` | string | No* | CSS widget name (`#id`). Required for `patch` upsert/remove. |
| `label` | string | Yes | Text to display. |
| `classes` | string[] | No | CSS classes to apply to the label. Default: `[]`. |
| `tooltip` | string | No | Tooltip text shown on hover. |
| `on_click` | string | No | Shell command to run on left click. |
| `on_right_click` | string | No | Shell command to run on right click. |
| `on_middle_click` | string | No | Shell command to run on middle click. |

---

## CLI Reference

```
waybar-dynamic-ctl [OPTIONS] <COMMAND>
```

**Options:**

| Flag | Default | Description |
|---|---|---|
| `-n`, `--name` | `waybar-dynamic` | Instance name (must match `name` in Waybar config). |

**Commands:**

| Command | Description |
|---|---|
| `send [JSON]` | Send a JSON IpcMessage. Reads from stdin if no argument is given. |

The JSON payload is validated and re-serialized as compact single-line JSON
before sending, so pretty-printed or multi-line input works correctly.

### Sending via argument

```sh
waybar-dynamic-ctl --name waybar_dynamic send '{"op":"clear"}'
```

### Sending via stdin (recommended for complex payloads)

```sh
echo '{"op":"clear"}' | waybar-dynamic-ctl --name waybar_dynamic send
```

```sh
cat my-widgets.json | waybar-dynamic-ctl --name waybar_dynamic send
```

---

## Examples

### Quick-launch bar + system status indicators

These two examples run as separate waybar-dynamic instances. The
quick-launch bar shows clickable buttons with Nerd Font icons. The
status indicators use CSS classes to reflect state — green for ok,
yellow for warnings, red for critical, and grey for muted/inactive.

**Screenshot 1** — VPN disconnected, 12 unread messages (critical):

![status critical](screenshot-1.png)

**Screenshot 2** — everything ok, inbox cleared:

![status ok](screenshot-2.png)

**Waybar config** (two instances, one per use-case):

```jsonc
"modules-center": ["cffi/launch", "cffi/status"],

"cffi/launch": {
    "module_path": "~/.config/waybar/modules/libwaybar_dynamic.so",
    "name": "launch",
    "spacing": 4
},
"cffi/status": {
    "module_path": "~/.config/waybar/modules/libwaybar_dynamic.so",
    "name": "status",
    "spacing": 6
}
```

**CSS** (`~/.config/waybar/style.css`):

```css
/* Quick Launch */
#waybar-dynamic.launch label {
    padding: 0 6px;
    color: #cdd6f4;
    font-size: 14px;
    border-radius: 4px;
}
#waybar-dynamic.launch label.hover {
    background: rgba(255, 255, 255, 0.1);
}

/* System Status */
#waybar-dynamic.status label          { padding: 0 8px; color: #a6adc8; font-size: 12px; }
#waybar-dynamic.status label.ok       { color: #a6e3a1; }
#waybar-dynamic.status label.warn     { color: #f9e2af; }
#waybar-dynamic.status label.critical { color: #f38ba8; font-weight: bold; }
#waybar-dynamic.status label.muted    { color: #6c7086; }
```

**Populate the quick-launch bar** (`set_all`):

```sh
waybar-dynamic-ctl --name launch send '{
    "op": "set_all",
    "widgets": [
        {"id": "ff",    "label": " Firefox",  "on_click": "firefox"},
        {"id": "term",  "label": " Terminal", "on_click": "kitty"},
        {"id": "files", "label": " Files",   "on_click": "thunar"},
        {"id": "code",  "label": " Code",     "on_click": "code"}
    ]
}'
```

**Set initial status** (`set_all`):

```sh
waybar-dynamic-ctl --name status send '{
    "op": "set_all",
    "widgets": [
        {"id": "vpn",  "label": "󰌾 VPN",  "classes": ["ok"],    "tooltip": "Connected to office-vpn"},
        {"id": "sync", "label": "󰑓 Sync", "classes": ["ok"],    "tooltip": "All files synced"},
        {"id": "mic",  "label": "󰍬 Mic",  "classes": ["muted"], "tooltip": "Microphone muted"},
        {"id": "mail", "label": "󰇮 3",    "classes": ["warn"],  "tooltip": "3 unread messages"}
    ]
}'
```

**Update individual indicators** (`patch` — only changes what's different):

```sh
# VPN dropped, mail piling up
waybar-dynamic-ctl --name status send '{
    "op": "patch",
    "upsert": [
        {"id": "vpn",  "label": "󰌿 VPN",  "classes": ["critical"], "tooltip": "VPN disconnected!"},
        {"id": "mail", "label": "󰇮 12",   "classes": ["critical"], "tooltip": "12 unread messages"}
    ]
}'
```

---

### Sway workspace indicator

Update the bar whenever the active workspace changes:

```sh
#!/bin/sh
# scripts/sway-workspaces.sh

send() {
    waybar-dynamic-ctl --name waybar_dynamic send "$1"
}

build_payload() {
    swaymsg -t get_workspaces | python3 -c "
import sys, json
workspaces = json.load(sys.stdin)
widgets = []
for ws in sorted(workspaces, key=lambda w: w['num']):
    classes = []
    if ws['focused']:
        classes.append('active')
    if ws['urgent']:
        classes.append('urgent')
    if not ws['visible']:
        classes.append('inactive')
    widgets.append({
        'id': 'ws-' + str(ws['num']),
        'label': ws['name'],
        'classes': classes,
        'on_click': 'swaymsg workspace ' + str(ws['num'])
    })
print(json.dumps({'op': 'set_all', 'widgets': widgets}))
"
}

# Initial render
send "$(build_payload)"

# Update on every workspace event
swaymsg -t subscribe '["workspace"]' --monitor | while read -r _; do
    send "$(build_payload)"
done
```

---

### Task counter

Show the number of pending tasks with a click-to-open action:

```sh
count=$(task status:pending count)
class=$([ "$count" -gt 0 ] && echo active || echo inactive)
payload=$(printf '{"op":"patch","upsert":[{"id":"tasks","label":" %s","classes":["%s"],"on_click":"foot task next","tooltip":"%s pending tasks"}]}' "$count" "$class" "$count")
waybar-dynamic-ctl --name waybar_dynamic send "$payload"
```

---

### Notification badge

Add or remove an urgent notification badge:

```sh
# Add badge
waybar-dynamic-ctl --name waybar_dynamic send \
    '{"op":"patch","upsert":[{"id":"notif","label":" 3","classes":["urgent"],"on_click":"swaync-client -t","tooltip":"3 unread notifications"}]}'

# Remove badge when dismissed
waybar-dynamic-ctl --name waybar_dynamic send \
    '{"op":"patch","remove":["notif"]}'
```

---

### Mixed patch: update one widget, remove another

```sh
waybar-dynamic-ctl --name waybar_dynamic send '{
    "op": "patch",
    "upsert": [
        {
            "id": "ws-2",
            "label": "2: web",
            "classes": ["active"],
            "on_click": "swaymsg workspace 2"
        }
    ],
    "remove": ["ws-5"]
}'
```

---

### Clear the bar

```sh
waybar-dynamic-ctl --name waybar_dynamic send '{"op":"clear"}'
```

---

### Reading JSON from a file

```sh
cat > /tmp/widgets.json << 'EOF'
{
    "op": "set_all",
    "widgets": [
        { "id": "ws-1", "label": "1: code",  "classes": ["active"],   "on_click": "swaymsg workspace 1" },
        { "id": "ws-2", "label": "2: web",   "classes": [],           "on_click": "swaymsg workspace 2" },
        { "id": "ws-3", "label": "3: mail",  "classes": ["urgent"],   "on_click": "swaymsg workspace 3" },
        { "id": "ws-4", "label": "4: music", "classes": ["inactive"], "on_click": "swaymsg workspace 4" }
    ]
}
EOF

cat /tmp/widgets.json | waybar-dynamic-ctl --name waybar_dynamic send
```

---

## Multiple Instances

You can place several independent instances on the same bar by giving each a
unique name:

```jsonc
{
    "modules-left":  ["cffi/workspaces"],
    "modules-right": ["cffi/tasks", "cffi/status"],

    "cffi/workspaces": {
        "module_path": "~/.config/waybar/modules/libwaybar_dynamic.so",
        "name": "workspaces",
        "spacing": 0
    },
    "cffi/tasks": {
        "module_path": "~/.config/waybar/modules/libwaybar_dynamic.so",
        "name": "tasks",
        "spacing": 4
    },
    "cffi/status": {
        "module_path": "~/.config/waybar/modules/libwaybar_dynamic.so",
        "name": "status",
        "spacing": 4
    }
}
```

Each instance gets its own socket:

```
/run/user/1000/waybar-dynamic-workspaces.sock
/run/user/1000/waybar-dynamic-tasks.sock
/run/user/1000/waybar-dynamic-status.sock
```

Target a specific instance with `--name`:

```sh
waybar-dynamic-ctl --name workspaces send '...'
waybar-dynamic-ctl --name tasks send '...'
```

Style instances independently:

```css
/* Workspaces instance */
.workspaces label.active { background: #3584e4; }

/* Tasks instance */
.tasks label { color: #a6e3a1; }
.tasks label.urgent { color: #f38ba8; font-weight: bold; }

/* Status instance */
.status label { font-size: 11px; color: #6c7086; }
```

### Multi-output behaviour

Waybar creates one bar per output (monitor). Each bar gets its own CFFI
module instance, all sharing the same `name`. waybar-dynamic handles this
transparently:

- **One socket per name** — only the first `init()` call creates the
  listener. Subsequent calls (from additional output bars) reuse the
  existing listener and shared state.
- **All bars updated together** — when a message arrives, every live
  container for that instance name is rebuilt.
- **Dead bars pruned automatically** — when an output is removed (e.g. a
  monitor is unplugged), the orphaned GTK container is detected via
  `is_realized()` and silently dropped on the next rebuild.

This means output hotplug, virtual output creation/removal, and
`swaymsg reload` all work without losing widget state.

---

## Troubleshooting

**Module not loading / `Missing or empty 'module_path'`**

The key in your config object must match the module name in `modules-left`
exactly. Both must use the same separator (prefer underscores):

```jsonc
// Correct
"modules-left": ["cffi/waybar_dynamic"],
"cffi/waybar_dynamic": { ... }

// Wrong — key mismatch
"modules-left": ["cffi/waybar_dynamic"],
"cffi/waybar-dynamic": { ... }
```

**`Connection refused` when sending a message**

The socket does not exist yet. Check that Waybar is running and the module
loaded successfully:

```sh
ls $XDG_RUNTIME_DIR/waybar-dynamic-*.sock
```

If the socket file is absent, check the Waybar log for errors:

```sh
waybar 2>&1 | grep -i dynamic
```

**Widgets appear but styling has no effect**

Verify that your CSS selectors match the actual widget tree using the GTK
Inspector:

```sh
GTK_DEBUG=interactive waybar
```

Click the crosshair icon and select a widget to inspect its CSS node name and
applied classes.

**Styling classes work but `#id` selector does not**

Make sure the `id` field is set in the `WidgetSpec`. The `#id` selector targets
the label directly — no child selector needed:

```css
/* Correct */
#ws-1 { color: #f9f06b; }

/* Also valid, scoped to the instance container */
.waybar_dynamic #ws-1 { color: #f9f06b; }
```
