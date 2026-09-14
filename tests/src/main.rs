use std::fs;

use anyhow::Result;
use engine_core::{App, Application, WindowSettings};
use log::LevelFilter;

fn main() -> Result<()> {
    setup_logger(LevelFilter::Debug)?;

    let window_settings = WindowSettings::default();
    let mut app = Application::new(window_settings);

    app.run()?;

    println!("Done");
    Ok(())
}

fn setup_logger(debug_level: LevelFilter) -> Result<()> {
    const LOG_FILE: &str = "output.log";
    let _ = fs::remove_file(LOG_FILE); // !! ignoring possible real errors
    fern::Dispatch::new()
        .format(|out, message, record| {
            out.finish(format_args!(
                "[{}][{}] {}",
                // "[{}]:[{}][{}] {}",
                // humantime::format_rfc3339_seconds(SystemTime::now()),
                record.target(),
                record.level(),
                message
            ))
        })
        .level(LevelFilter::Error)
        .level_for("engine_core", debug_level)
        .level_for(module_path!(), debug_level)
        .chain(std::io::stdout())
        .chain(fern::log_file(LOG_FILE)?)
        .apply()?;
    Ok(())
}
