mod controller;
mod preferences;
mod view;
slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1).peekable();
    match args.peek().and_then(|s| s.to_str()) {
        Some("--help" | "-h") => {
            println!(
                "Usage: misty-media [--] [FILE ...]\n       misty-media --version | --license | --help\nOpen files for inspection without autoplay."
            );
            return Ok(());
        }
        Some("--license") => {
            print!("{}", include_str!("../LICENSE"));
            return Ok(());
        }
        Some("--version") => {
            println!("Misty Media {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        Some("--") => {
            args.next();
        }
        _ => (),
    }
    let first = args.next().map(std::path::PathBuf::from);
    for file in args {
        let mut child = std::process::Command::new(std::env::current_exe()?)
            .arg("--")
            .arg(file)
            .spawn()?;
        std::thread::spawn(move || {
            let _ = child.wait();
        });
    }
    controller::run(first)
}
