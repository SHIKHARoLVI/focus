// Project layout (place files accordingly):
// basic_graphics_app/
// ├─ Cargo.toml
// └─ src/
//    └─ main.rs

// ---------------------- Cargo.toml ----------------------
// Paste this into Cargo.toml at the project root

// ---------------------- src/main.rs ----------------------
// A tiny graphics application using minifb that draws an animated
// moving square over a simple gradient background.

use minifb::{Key, Window, WindowOptions};
use std::time::Instant;

const WIDTH: usize = 800;
const HEIGHT: usize = 600;

fn main() {
    let mut window = Window::new(
        "Basic Graphics App - ESC to exit",
        WIDTH,
        HEIGHT,
        WindowOptions::default(),
    )
    .unwrap_or_else(|e| {
        panic!("Unable to open window: {}", e);
    });

    // Limit to max ~60 fps
    window.limit_update_rate(Some(std::time::Duration::from_millis(16)));

    let mut buffer: Vec<u32> = vec![0; WIDTH * HEIGHT];

    let start = Instant::now();

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let t = start.elapsed().as_secs_f32();

        // Draw gradient background
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let fx = x as f32 / WIDTH as f32;
                let fy = y as f32 / HEIGHT as f32;
                let r = (fx * 255.0) as u32;
                let g = (fy * 255.0) as u32;
                let b = (((fx + fy) * 0.5) * 255.0) as u32;
                buffer[y * WIDTH + x] = (r << 16) | (g << 8) | b;
            }
        }

        // Moving square parameters
        let sq_size = 80usize;
        let cx = ((WIDTH as f32 * 0.5) + (t.sin() * 200.0)) as isize;
        let cy = ((HEIGHT as f32 * 0.5) + (t.cos() * 120.0)) as isize;

        // Draw the square (clamp to screen)
        let half = (sq_size / 2) as isize;
        let x0 = (cx - half).max(0) as usize;
        let y0 = (cy - half).max(0) as usize;
        let x1 = (cx + half).min((WIDTH - 1) as isize) as usize;
        let y1 = (cy + half).min((HEIGHT - 1) as isize) as usize;

        let color = blend_u32(
            0xFF_00_80,
            0xFF_FF_FF,
            ((t.sin() * 0.5 + 0.5) * 255.0) as u8,
        );

        for y in y0..=y1 {
            for x in x0..=x1 {
                buffer[y * WIDTH + x] = color;
            }
        }

        // Simple frame debug in title
        let fps = 1.0 / start.elapsed().as_secs_f32().max(1.0);
        let _ = window.set_title(&format!("Basic Graphics App - t={:.2}s", t));

        // Update window with the buffer
        window.update_with_buffer(&buffer, WIDTH, HEIGHT).unwrap();
    }
}

// Blend two RGB u32 colors (0xRRGGBB) by alpha (0..255)
fn blend_u32(a: u32, b: u32, alpha: u8) -> u32 {
    let ar = ((a >> 16) & 0xFF) as u32;
    let ag = ((a >> 8) & 0xFF) as u32;
    let ab = (a & 0xFF) as u32;

    let br = ((b >> 16) & 0xFF) as u32;
    let bg = ((b >> 8) & 0xFF) as u32;
    let bb = (b & 0xFF) as u32;

    let ia = alpha as u32;
    let ir = (ar * ia + br * (255 - ia)) / 255;
    let ig = (ag * ia + bg * (255 - ia)) / 255;
    let ib = (ab * ia + bb * (255 - ia)) / 255;

    (ir << 16) | (ig << 8) | ib
}
