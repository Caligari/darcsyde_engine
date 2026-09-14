use std::fmt::Display;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum KeyCode {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    L,
    M,
    N,
    O,
    P,
    Q,
    R,
    S,
    T,
    U,
    V,
    W,
    X,
    Y,
    Z,
    // still need a lot of keys
    Space,
    Escape,
    Unknown,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Back,
    Forward,
    Other(u16),
}

/// The top-level enum for anything that happens outside the engine
/// that the engine needs to know about.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub enum EngineEvent {
    /// Window requests close
    Quit,

    /// Window size change
    Resized {
        width: u16,
        height: u16,
    },
    Rescale {
        scale_factor: f64,
    },

    /// Keyboard key was pressed or released
    KeyboardInput {
        key: KeyCode,
        pressed: bool,
    },

    /// Mouse cursor has moved
    CursorMoved {
        x: f64,
        y: f64,
    },

    /// Mouse button clicked or released
    MouseInput {
        button: MouseButton,
        pressed: bool,
    },
}

impl Display for EngineEvent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use EngineEvent::*;
        write!(
            f,
            "{}",
            match self {
                Quit => "Quit event",
                Resized { .. } => "Resize event",
                Rescale { .. } => "Rescale event",
                KeyboardInput { .. } => "KeyboardInput event",
                CursorMoved { .. } => "CursorMoved event",
                MouseInput { .. } => "MouseInput event",
            }
        )
    }
}
