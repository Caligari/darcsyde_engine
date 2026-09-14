use glam::DVec2;
use log::error;
use winit::{
    event::{ElementState, WindowEvent},
    keyboard::{self, PhysicalKey},
};

use crate::{
    events::{EngineEvent, KeyCode, MouseButton},
    screen::Screen,
};

#[allow(dead_code)]
pub fn translate_winit_event(event: &WindowEvent, screen: &Screen) -> Option<EngineEvent> {
    match event {
        WindowEvent::CloseRequested => Some(EngineEvent::Quit),
        WindowEvent::Resized(new_size) => {
            let std::result::Result::Ok(width) = new_size.width.try_into() else {
                error!("resize passed width outside u16 range");
                return None;
            };
            let std::result::Result::Ok(height) = new_size.height.try_into() else {
                error!("resize passed width outside u16 range");
                return None;
            };
            Some(EngineEvent::Resized { width, height })
        }
        WindowEvent::KeyboardInput { event, .. } => {
            let pressed = event.state == ElementState::Pressed;
            // Map specific winit key
            let PhysicalKey::Code(k_code) = event.physical_key else {
                return None;
            };
            let key = match k_code {
                keyboard::KeyCode::KeyA => KeyCode::A,
                keyboard::KeyCode::KeyB => KeyCode::B,
                keyboard::KeyCode::KeyC => KeyCode::C,
                keyboard::KeyCode::KeyD => KeyCode::D,
                keyboard::KeyCode::KeyE => KeyCode::E,
                keyboard::KeyCode::KeyF => KeyCode::F,
                keyboard::KeyCode::KeyG => KeyCode::G,
                keyboard::KeyCode::KeyH => KeyCode::H,
                keyboard::KeyCode::KeyI => KeyCode::I,
                keyboard::KeyCode::KeyJ => KeyCode::J,
                keyboard::KeyCode::KeyK => KeyCode::K,
                keyboard::KeyCode::KeyL => KeyCode::L,
                keyboard::KeyCode::KeyM => KeyCode::M,
                keyboard::KeyCode::KeyN => KeyCode::N,
                keyboard::KeyCode::KeyO => KeyCode::O,
                keyboard::KeyCode::KeyP => KeyCode::P,
                keyboard::KeyCode::KeyQ => KeyCode::Q,
                keyboard::KeyCode::KeyR => KeyCode::R,
                keyboard::KeyCode::KeyS => KeyCode::S,
                keyboard::KeyCode::KeyT => KeyCode::T,
                keyboard::KeyCode::KeyU => KeyCode::U,
                keyboard::KeyCode::KeyV => KeyCode::V,
                keyboard::KeyCode::KeyW => KeyCode::W,
                keyboard::KeyCode::KeyX => KeyCode::X,
                keyboard::KeyCode::KeyY => KeyCode::Y,
                keyboard::KeyCode::KeyZ => KeyCode::Z,
                keyboard::KeyCode::Space => KeyCode::Space,
                keyboard::KeyCode::Escape => KeyCode::Escape,
                _ => KeyCode::Unknown,
            };
            Some(EngineEvent::KeyboardInput { key, pressed })
        }
        WindowEvent::CursorMoved { position, .. } => {
            let physical = DVec2 {
                x: position.x,
                y: position.y,
            };
            Some(screen.normalize_mouse_event(physical))
        }
        WindowEvent::MouseInput { state, button, .. } => {
            let pressed = state.is_pressed();
            let btn = match button {
                winit::event::MouseButton::Left => MouseButton::Left,
                winit::event::MouseButton::Right => MouseButton::Right,
                winit::event::MouseButton::Middle => MouseButton::Middle,
                winit::event::MouseButton::Back => MouseButton::Back,
                winit::event::MouseButton::Forward => MouseButton::Forward,
                winit::event::MouseButton::Other(id) => MouseButton::Other(*id),
            };
            Some(EngineEvent::MouseInput {
                button: btn,
                pressed,
            })
        }
        _ => None,
    }
}
