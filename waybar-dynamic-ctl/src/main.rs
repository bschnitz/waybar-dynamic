use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;
use std::process::ExitCode;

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

fn run() -> Result<(), String> {
    let cli = Cli::parse();

    match cli.command {
        Command::Send { json } => {
            let raw = match json {
                Some(s) => s,
                None => {
                    let mut buf = String::new();
                    io::stdin()
                        .read_to_string(&mut buf)
                        .map_err(|e| format!("failed to read stdin: {e}"))?;
                    buf
                }
            };

            // Validate and re-serialize as compact single-line JSON.
            let msg: IpcMessage = serde_json::from_str(&raw)
                .map_err(|e| format!("invalid JSON: {e}"))?;
            let compact = serde_json::to_string(&msg)
                .map_err(|e| format!("failed to serialize: {e}"))?;

            let path = socket_path(&cli.name);
            let mut stream = UnixStream::connect(&path)
                .map_err(|e| format!("could not connect to {}: {e}", path.display()))?;

            stream
                .write_all(compact.as_bytes())
                .map_err(|e| format!("failed to write: {e}"))?;
            stream
                .write_all(b"\n")
                .map_err(|e| format!("failed to write delimiter: {e}"))?;
            stream
                .flush()
                .map_err(|e| format!("failed to flush: {e}"))?;
        }
    }

    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        }
    }
}
