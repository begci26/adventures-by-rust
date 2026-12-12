use glutin_window::GlutinWindow;
use graphics::*;
use opengl_graphics::{GlGraphics, OpenGL};
use piston::input::{RenderArgs, UpdateArgs};
use piston::window::WindowSettings;

const BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];

pub struct GraphicsConfig {
    pub title: String,
    pub width: u32,
    pub height: u32,
}

impl GraphicsConfig {
    pub fn new(title: &str, width: u32, height: u32) -> Self {
        Self {
            title: title.to_string(),
            width,
            height,
        }
    }
}

impl App {
    pub fn new(config: GraphicsConfig) -> Self {
        let opengl = OpenGL::V3_2;

        let settings: GlutinWindow =
            WindowSettings::new(config.title, [config.width, config.height])
                .graphics_api(opengl)
                .exit_on_esc(true)
                .build()
                .unwrap();

        Self {
            window: GameWindow {
                settings,
                gl: GlGraphics::new(opengl),
            },
            x: config.width as f64 / 2.0,
            y: config.height as f64 / 2.0,
            rotation: 0.0,
        }
    }

    pub fn input(&mut self, button: &Button) {
        if let Button::Keyboard(key) = *button {
            match key {
                // For simplicity's sake we directly
                // modify the player struct here.
                Key::Up => self.player.y -= UNIT_MOVE,
                Key::Down => self.player.y += UNIT_MOVE,
                Key::Left => self.player.x -= UNIT_MOVE,
                Key::Right => self.player.x += UNIT_MOVE,
                Key::Space => (), // Fire bullets!
                _ => (),          // Ignore all other
            }
        }
    }

    // Handle rendering any objects on screen.
    pub fn render(&mut self, args: &RenderArgs) {
        // Get the location of the "player" we want to render.
        let rotation = self.rotation;
        let x = self.x;
        let y = self.y;

        // Create a little square and render it on screen.
        let square = rectangle::square(0.0, 0.0, 50.0);
        self.window.gl.draw(args.viewport(), |c, gl| {
            // Clear the screen.
            clear(BLACK, gl);
            // Place object on screen
            let transform = c
                .transform
                .trans(x, y)
                // Handle any rotation
                .rot_rad(rotation)
                // Center object on coordinate.
                .trans(-25.0, -25.0);
            // Draw a box rotating around the middle of the screen.
            rectangle(RED, square, transform, gl);
        });
    }

    // Update any animation, etc.
    pub fn update(&mut self, args: &UpdateArgs) {
        // Rotate 2 radians per second.
        self.rotation += 2.0 * args.dt;
    }
}

pub struct GameWindow {
    pub settings: GlutinWindow,
    pub gl: GlGraphics,
}

pub struct App {
    pub window: GameWindow,
    pub x: f64,
    pub y: f64,
    pub rotation: f64,
}
