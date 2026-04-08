use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;

use clap::{Parser, Subcommand};
use waybar_dynamic_core::protocol::IpcMessage;
use waybar_dynamic_core::socket::socket_path;

#[derive(Parser)]
#[command(
    name = "waybar-dynamic-ctl",
    about = "Control a waybar-dynamic CFFI module instance",
    version
)]
struct Cli {
    /// Name of the module instance (matches the suffix after `cffi/` in waybar config).
    #[arg(short, long, default_value = "waybar-dynamic")]
    name: String,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Send a raw JSON IpcMessage to the module.
    Send {
        /// The JSON payload. If omitted, reads from stdin.
        json: Option<String>,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Send { json } => {
            let raw = match json {
                Some(s) => s,
                None => {
                    let mut buf = String::new();
                    io::stdin()
                        .read_to_string(&mut buf)
                        .expect("failed to read stdin");
                    buf
                }
            };

            // Validate and re-serialize as compact single-line JSON.
            // This ensures the message is always on one line regardless of
            // how the input was formatted (pretty-printed, multi-line, etc.).
            let msg: IpcMessage =
                serde_json::from_str(&raw).expect("invalid JSON: not a valid IpcMessage");
            let compact =
                serde_json::to_string(&msg).expect("failed to serialize message");

            let path = socket_path(&cli.name);
            let mut stream = UnixStream::connect(&path).unwrap_or_else(|e| {
                eprintln!(
                    "error: could not connect to socket {}: {}",
                    path.display(),
                    e
                );
                std::process::exit(1);
            });

            // Send compact JSON followed by newline as message delimiter.
            stream
                .write_all(compact.as_bytes())
                .expect("failed to write to socket");
            stream
                .write_all(b"\n")
                .expect("failed to write delimiter");
            stream.flush().expect("failed to flush socket");
        }
    }
}
