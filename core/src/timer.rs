#![allow(dead_code)]

use linearize::{Linearize, StaticMap, static_map};
use log::warn;
use std::{
    thread::sleep,
    time::{Duration, Instant},
};

const ONE_MILISECOND: f32 = 1.0 / 1000.0; // seconds
const MAX_FRAME_TIME: f32 = 0.25; // one quarter of a second
const MAX_UPDATES_IN_FRAME: u8 = 5;

#[derive(Debug, Clone)]
pub struct EngineFrameTimer {
    start_time: Instant,
    total_time: f64,
    target_fps: f32,
    fixed_delta_time: f32,
    accumulator: f32,
    last_time: Instant,
    updates_in_frame: u8,
    dropped_frames: u16,
    timer_scales: StaticMap<TimerName, f32>,
}

impl EngineFrameTimer {
    pub fn new(target_fps: f32) -> Self {
        let timer_scales = static_map! { _ => 1.0 };
        EngineFrameTimer {
            target_fps,
            fixed_delta_time: fixed_delta_timew(target_fps),
            accumulator: 0.0,
            total_time: 0.0,
            start_time: Instant::now(),
            last_time: Instant::now(),
            updates_in_frame: 0,
            dropped_frames: 0,
            timer_scales,
        }
    }

    pub fn get_timer_delta(&self, timer: TimerName) -> f32 {
        self.accumulator * self.timer_scales[timer]
    }

    pub fn set_timer_scale(&mut self, timer: TimerName, scale: f32) {
        self.timer_scales[timer] = scale;
    }

    pub fn update(&mut self) {
        let now = Instant::now();
        let frame_duration = {
            let dur = now.duration_since(self.last_time).as_secs_f32();
            // slow down if we are running too fast
            if dur < ONE_MILISECOND {
                // put this back!
                // warn!("minimum frame time detected, sleeping for 1 millisecond");
                sleep(Duration::from_millis(1));
                dur + ONE_MILISECOND
            } else {
                dur
            }
        };

        self.total_time = now.duration_since(self.start_time).as_secs_f64();
        self.last_time = now;
        self.accumulator += frame_duration;
        self.updates_in_frame = 0;
    }

    /// Returns true if we have accumulated a complete frame
    /// or false if we do not have a full frame accumulated.
    pub fn consume_frame_tick(&mut self) -> bool {
        // need to provide TimerName -> scale access?
        if self.accumulator > MAX_FRAME_TIME {
            warn!(
                "engine timer spike detected: accumulated {} seconds; clamping to {}",
                self.accumulator, MAX_FRAME_TIME
            );
            self.accumulator = MAX_FRAME_TIME;
        }
        if self.accumulator > self.fixed_delta_time {
            self.accumulator -= self.fixed_delta_time;
            self.updates_in_frame += 1;
            if self.updates_in_frame >= MAX_UPDATES_IN_FRAME {
                warn!(
                    "too many updates in one frame - discarding {} accumulated time",
                    self.accumulator
                );
                self.accumulator = 0.0;
                self.dropped_frames = self.dropped_frames.saturating_add(1);
            }
            true // we have accumulated and absorbed a frame
        } else {
            false
        }
    }

    pub fn render_alpha(&self) -> f32 {
        self.accumulator / self.fixed_delta_time
    }

    pub fn set_target_fps(&mut self, new_target_fps: f32) {
        if new_target_fps != self.target_fps {
            self.target_fps = new_target_fps;
            self.fixed_delta_time = fixed_delta_timew(new_target_fps);
        }
    }
}

fn fixed_delta_timew(target_fps: f32) -> f32 {
    1.0 / target_fps
}

// ============================
//
#[derive(Debug, Clone, Copy, PartialEq, Eq, Linearize)]
pub enum TimerName {
    Physics,
    Game,
    Aux1,
    Aux2,
}
