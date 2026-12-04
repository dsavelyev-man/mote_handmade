use std::collections::HashSet;

use bevy_ecs::resource::Resource;
use winit::{
    dpi::PhysicalPosition,
    event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent},
    keyboard::{KeyCode, PhysicalKey},
};

/// Keyboard and mouse state, updated from winit window events.
///
/// "Pressed" means held down. "Just pressed" / "just released" are true only
/// for the frame in which the transition happened. Call [`Input::end_frame`]
/// once per frame to clear the per-frame state.
#[derive(Resource, Default, Debug)]
pub struct Input {
    keys_pressed: HashSet<KeyCode>,
    keys_just_pressed: HashSet<KeyCode>,
    keys_just_released: HashSet<KeyCode>,

    mouse_pressed: HashSet<MouseButton>,
    mouse_just_pressed: HashSet<MouseButton>,
    mouse_just_released: HashSet<MouseButton>,

    cursor_position: Option<PhysicalPosition<f64>>,
    cursor_delta: (f64, f64),
    scroll_delta: (f32, f32),
}

impl Input {
    /// Updates the input state from a winit window event.
    pub fn handle_window_event(&mut self, event: &WindowEvent) {
        match event {
            WindowEvent::KeyboardInput {
                event:
                    winit::event::KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        state,
                        repeat,
                        ..
                    },
                ..
            } => match state {
                ElementState::Pressed => {
                    // Ignore OS key-repeat so "just pressed" fires once per press.
                    if self.keys_pressed.insert(*code) && !*repeat {
                        self.keys_just_pressed.insert(*code);
                    }
                }
                ElementState::Released => {
                    self.keys_pressed.remove(code);
                    self.keys_just_released.insert(*code);
                }
            },
            WindowEvent::MouseInput { state, button, .. } => match state {
                ElementState::Pressed => {
                    if self.mouse_pressed.insert(*button) {
                        self.mouse_just_pressed.insert(*button);
                    }
                }
                ElementState::Released => {
                    self.mouse_pressed.remove(button);
                    self.mouse_just_released.insert(*button);
                }
            },
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(last) = self.cursor_position {
                    self.cursor_delta.0 += position.x - last.x;
                    self.cursor_delta.1 += position.y - last.y;
                }
                self.cursor_position = Some(*position);
            }
            WindowEvent::CursorLeft { .. } => {
                self.cursor_position = None;
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (x, y) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (*x, *y),
                    MouseScrollDelta::PixelDelta(pos) => (pos.x as f32, pos.y as f32),
                };
                self.scroll_delta.0 += x;
                self.scroll_delta.1 += y;
            }
            WindowEvent::Focused(false) => {
                // Losing focus means we won't see the releases, so clear held state.
                for key in self.keys_pressed.drain() {
                    self.keys_just_released.insert(key);
                }
                for button in self.mouse_pressed.drain() {
                    self.mouse_just_released.insert(button);
                }
            }
            _ => {}
        }
    }

    /// Clears per-frame state. Call once per frame after input has been read.
    pub fn end_frame(&mut self) {
        self.keys_just_pressed.clear();
        self.keys_just_released.clear();
        self.mouse_just_pressed.clear();
        self.mouse_just_released.clear();
        self.cursor_delta = (0.0, 0.0);
        self.scroll_delta = (0.0, 0.0);
    }

    pub fn key_pressed(&self, key: KeyCode) -> bool {
        self.keys_pressed.contains(&key)
    }

    pub fn key_just_pressed(&self, key: KeyCode) -> bool {
        self.keys_just_pressed.contains(&key)
    }

    pub fn key_just_released(&self, key: KeyCode) -> bool {
        self.keys_just_released.contains(&key)
    }

    pub fn mouse_pressed(&self, button: MouseButton) -> bool {
        self.mouse_pressed.contains(&button)
    }

    pub fn mouse_just_pressed(&self, button: MouseButton) -> bool {
        self.mouse_just_pressed.contains(&button)
    }

    pub fn mouse_just_released(&self, button: MouseButton) -> bool {
        self.mouse_just_released.contains(&button)
    }

    /// Cursor position in physical pixels, or `None` if the cursor is outside the window.
    pub fn cursor_position(&self) -> Option<PhysicalPosition<f64>> {
        self.cursor_position
    }

    /// Cursor movement since the last `end_frame`, in physical pixels.
    pub fn cursor_delta(&self) -> (f64, f64) {
        self.cursor_delta
    }

    /// Scroll wheel movement since the last `end_frame`.
    pub fn scroll_delta(&self) -> (f32, f32) {
        self.scroll_delta
    }
}
