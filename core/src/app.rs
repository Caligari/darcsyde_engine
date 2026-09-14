use anyhow::Result;

use crate::{ENGINE_CORE_NAME, window::WindowSettings};

pub trait App {
    fn new(window_settings: WindowSettings) -> Self;
    fn run(&mut self) -> Result<()>;
    fn version_string(&self) -> String {
        format!("{} version {}", ENGINE_CORE_NAME, env!("CARGO_PKG_VERSION"))
    }
}
