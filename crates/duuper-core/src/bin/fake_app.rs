//! Test fixture that behaves like a desktop app: it records its arguments in
//! the data folder and stays alive until stopped.

use std::time::Duration;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(dir) = args.iter().find_map(|a| a.strip_prefix("--user-data-dir=")) {
        std::fs::write(std::path::Path::new(dir).join("argv.txt"), args.join("\n"))?;
    }
    std::thread::sleep(Duration::from_secs(60));
    Ok(())
}
