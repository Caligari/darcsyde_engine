use std::sync::Arc;

use anyhow::Result;
use log::{debug, error, info};
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalSize},
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
};

use crate::{
    App, WindowSettings,
    backend::winit_events::translate_winit_event,
    bus::EventBus,
    events::{self, EngineEvent},
    screen::Screen,
    timer::EngineFrameTimer,
};

type WinitWindow = Arc<winit::window::Window>;

pub struct WinitApplication {
    settings: WindowSettings, // do we need this? just for setting title?
    state: Option<WindowState>,
    event_bus: EventBus,
    screen: Screen,
    timer: EngineFrameTimer,
}

impl App for WinitApplication {
    fn new(settings: WindowSettings) -> Self {
        info!("Creating new WinitApplication");
        let width = settings.width;
        let height = settings.height;
        let target_fps = settings.target_fps;
        let app = WinitApplication {
            settings,
            state: None,
            event_bus: EventBus::new(),
            screen: Screen::new(width, height, 1.0),
            timer: EngineFrameTimer::new(target_fps),
        };
        info!("Starting {}", app.version_string());
        app
    }

    fn run(&mut self) -> Result<()> {
        info!("Running WinitApplication event loop");

        // Create event loop
        let event_loop = EventLoop::with_user_event().build()?;

        // Control flow setting
        event_loop.set_control_flow(ControlFlow::Poll);

        // Enter infinite loop
        event_loop.run_app(self)?;

        Ok(())
    }
}

impl ApplicationHandler<WindowState> for WinitApplication {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        debug!("Resumed winitApplication");
        let window_attributes = winit::window::Window::default_attributes()
            .with_title(&self.settings.title)
            .with_transparent(false)
            .with_visible(true)
            .with_inner_size(LogicalSize::new(self.settings.width, self.settings.height));

        info!(
            "Creating winit Window ({}x{})",
            self.settings.width, self.settings.height
        );
        let window = Arc::new(
            event_loop
                .create_window(window_attributes)
                .expect("unable to create winit window"),
        );

        {
            self.state = Some(
                pollster::block_on(WindowState::new(window))
                    .expect("unable to create window state"),
            );
            {
                let Some(window) = &self.state else {
                    unreachable!() // just set this on the previous line
                };
                let std::result::Result::Ok(physical_width) = window.inner_size().width.try_into()
                else {
                    error!("created window has width outside u16 range");
                    return;
                };
                let std::result::Result::Ok(physical_height) =
                    window.inner_size().height.try_into()
                else {
                    error!("created window has outside u16 range");
                    return;
                };

                let scale_factor = window.scale_factor();
                debug!("resetting screen to {physical_width}x{physical_height} : {scale_factor}");
                self.screen
                    .reset(physical_width, physical_height, scale_factor);
            }
        }
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: WindowState) {
        self.state = Some(event);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        match self.process_window_event(event_loop, window_id, event) {
            EventResult::Procesed => (),
            EventResult::NoWindow => (),
            EventResult::Unprocessed(event) => {
                match event {
                    WindowEvent::RedrawRequested => {
                        // This is the game tick
                        match self.game_tick() {
                            GameTickResult::Quit => event_loop.exit(),

                            GameTickResult::Nothing => {
                                let Some(window_state) = &mut self.state else {
                                    unreachable!(); // previously checked
                                };
                                window_state.request_redraw(self.timer.render_alpha())
                            }
                        }
                    }

                    _ => {}
                }
            }
        }
    }
}

impl WinitApplication {
    /// handle window events that we can process
    fn process_window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: WindowEvent,
    ) -> EventResult {
        let window_state = {
            if let Some(state) = &mut self.state {
                state
            } else {
                return EventResult::NoWindow;
            }
        };

        if let Some(engine_event) = translate_winit_event(&event, &self.screen) {
            use EngineEvent::*;
            match engine_event {
                Quit => event_loop.exit(),

                Resized { width, height } => {
                    self.screen.physical_width = width;
                    self.screen.physical_height = height;
                    info!("resizing window to {width}x{height}");
                    window_state.resize(width, height);
                }

                Rescale { scale_factor } => {
                    let suggested_size = window_state.inner_size();
                    let std::result::Result::Ok(width) = suggested_size.width.try_into() else {
                        error!("rescale passed width outside u16 range");
                        return EventResult::Procesed;
                    };
                    let std::result::Result::Ok(height) = suggested_size.height.try_into() else {
                        error!("rescale passed width outside u16 range");
                        return EventResult::Procesed;
                    };
                    self.screen.scale_factor = scale_factor;
                    self.screen.physical_width = width;
                    self.screen.physical_height = height;
                    info!("rescale window to {scale_factor}");
                }

                KeyboardInput { .. } => self.event_bus.push(engine_event),
                MouseInput { .. } => self.event_bus.push(engine_event),
                CursorMoved { .. } => self.event_bus.push(engine_event),
            }

            EventResult::Procesed
        } else {
            EventResult::Unprocessed(event)
        }
    }

    /// One tick of the game engine
    /// Only called if state exists
    fn game_tick(&mut self) -> GameTickResult {
        // Simulation step
        self.timer.update();

        while self.timer.consume_frame_tick() {
            // physics goes here
            // bus
            for event in self.event_bus.poll() {
                match event {
                    EngineEvent::KeyboardInput {
                        key: events::KeyCode::Escape,
                        pressed: true,
                    } => {
                        debug!("Pressed Escape => trigger quit");
                        return GameTickResult::Quit;
                    }

                    _ => {}
                }
            }
        }

        // Render step - on return
        GameTickResult::Nothing
    }
}

// =============================
//  WindowState
// should it implement trait Window?
pub struct WindowState {
    window: WinitWindow,
}

impl WindowState {
    pub async fn new(window: WinitWindow) -> Result<Self> {
        Ok(WindowState { window })
    }

    pub fn resize(&mut self, _width: u16, _height: u16) {
        // something
    }

    pub fn request_redraw(&mut self, _clock_alpha: f32) {
        self.window.request_redraw();

        // and more
    }

    pub fn inner_size(&self) -> PhysicalSize<u32> {
        self.window.inner_size()
    }

    pub fn scale_factor(&self) -> f64 {
        self.window.scale_factor()
    }
}

// =============================
//

#[derive(Debug, Clone)]
enum EventResult {
    NoWindow,
    Procesed,
    Unprocessed(WindowEvent),
}

#[derive(Debug, Clone, Copy)]
enum GameTickResult {
    Nothing,
    Quit,
}
