use std::any::Any;

use glam::Vec3A;

mod app;
mod backend;
mod bus;
mod entity;
mod events;
mod executor;
mod screen;
mod systems;
mod timer;
mod window;
mod world;

pub use app::App;
pub use window::WindowSettings;

use crate::bus::EventBus;

const ENGINE_CORE_NAME: &str = "Darcsyde Engine core";

// for winit backend
#[cfg(feature = "winit")]
pub type Application = backend::WinitApplication;

pub trait Component: Send + Sync + 'static {}
pub trait Resource: Any + Send + Sync + 'static {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

// ====================
//  EngineContext
//
// A system that needs to fire events doesn't own the bus,
// it just borrows it temporarily via the Context
pub struct EngineContext<'a> {
    pub bus: &'a mut EventBus,
    pub delta_time: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct Transform {
    previous: TransInterior,
    pub current: TransInterior,
}

impl Transform {
    pub fn identity() -> Self {
        Transform {
            previous: TransInterior::identity(),
            current: TransInterior::identity(),
        }
    }

    pub fn teleport_to(&mut self, destination: &TransInterior) {
        self.current = *destination;
        self.previous = *destination;
    }

    /// Must be called before physics step
    pub fn snapshot(&mut self) {
        self.previous = self.current;
    }

    /// Called during render phase to take account of partial frame
    pub fn interpolate(&self, alpha: f32) -> TransInterior {
        self.current.interpolate(&self.previous, alpha)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TransInterior {
    pub position: Vec3A,
    pub rotation: Vec3A,
    pub scale: Vec3A,
}

impl TransInterior {
    pub fn identity() -> Self {
        TransInterior {
            position: Vec3A::ZERO,
            rotation: Vec3A::ZERO,
            scale: Vec3A::ONE,
        }
    }

    pub fn interpolate(&self, previous: &TransInterior, alpha: f32) -> Self {
        TransInterior {
            position: previous.position.lerp(self.position, alpha),
            rotation: previous.rotation.lerp(self.rotation, alpha),
            scale: previous.scale.lerp(self.scale, alpha),
        }
    }
}
