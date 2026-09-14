use glam::{DVec2, U16Vec2};

use crate::events::EngineEvent;

#[derive(Debug, Clone, Copy)]
pub struct Screen {
    // Exact numbers of pixels
    pub physical_width: u16,
    pub physical_height: u16,

    // The defined scaling ratio
    pub scale_factor: f64,
}

#[allow(dead_code)]
impl Screen {
    pub fn new(physical_width: u16, physical_height: u16, scale_factor: f64) -> Self {
        Screen {
            physical_width,
            physical_height,
            scale_factor,
        }
    }

    pub fn reset(&mut self, physical_width: u16, physical_height: u16, scale_factor: f64) {
        self.physical_width = physical_width;
        self.physical_height = physical_height;
        self.scale_factor = scale_factor;
    }

    pub fn logical_width(&self) -> f32 {
        self.physical_width as f32 / self.scale_factor as f32
    }

    pub fn logical_height(&self) -> f32 {
        self.physical_height as f32 / self.scale_factor as f32
    }

    /// Converts a physical coordinate to a logical one
    pub fn physical_to_logical(&self, physical: DVec2) -> DVec2 {
        DVec2 {
            x: (physical.x / self.scale_factor),
            y: (physical.y / self.scale_factor),
        }
    }

    pub fn logical_to_physical(&self, logical: DVec2) -> U16Vec2 {
        U16Vec2 {
            x: (logical.x * self.scale_factor) as u16,
            y: (logical.y * self.scale_factor) as u16,
        }
    }

    pub fn normalize_mouse_event(&self, physical: DVec2) -> EngineEvent {
        // convert raw pixels into logical ones
        let logical = self.physical_to_logical(physical);
        EngineEvent::CursorMoved {
            x: logical.x,
            y: logical.y,
        }
    }
}
