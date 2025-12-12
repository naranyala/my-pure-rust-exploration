// inspired_raylib.rs
//
// COMPILATION INSTRUCTIONS:
// =========================
// This code is designed to be compiled directly with rustc, not cargo.
// Make sure you have the raylib library installed on your system.
//
// On Linux (Debian/Ubuntu):
// sudo apt-get install libraylib-dev
//
// On macOS (with Homebrew):
// brew install raylib
//
// Then compile from your terminal:
//
// FOR LINUX:
// rustc --edition 2021 -C panic=abort inspired_raylib.rs -o inspired_raylib -L /usr/lib
//
// FOR MACOS:
// rustc --edition 2021 -C panic=abort inspired_raylib.rs -o inspired_raylib -lframework=OpenGL -lframework=Cocoa -lframework=IOKit -lframework=CoreFoundation -lframework=CoreVideo

// 1. CORE ATTRIBUTES
// We are not using the Rust standard library.
#![no_std]
// We are not using the default `main` runtime provided by `std`.
#![no_main]

// 2. MANUAL LINKING
// Here we tell the compiler which libraries to link against.
// This replaces the `build.rs` script from a Cargo project.
// The list of libraries can vary by operating system.
#[link(name = "raylib")]
#[link(name = "m")]       // Math library
#[link(name = "pthread")] // POSIX threads
#[link(name = "dl")]      // Dynamic linking library
#[link(name = "rt")]      // Real-time extensions
#[link(name = "GL")]      // OpenGL
#[link(name = "c")]       // C standard library
extern "C" {
    // Core window management
    pub fn InitWindow(width: i32, height: i32, title: *const u8);
    pub fn WindowShouldClose() -> bool;
    pub fn CloseWindow();
    pub fn SetTargetFPS(fps: i32);

    // Drawing functions
    pub fn BeginDrawing();
    pub fn EndDrawing();
    pub fn ClearBackground(color: Color);
    pub fn DrawText(text: *const u8, posX: i32, posY: i32, fontSize: i32, color: Color);
    pub fn DrawRectangle(posX: i32, posY: i32, width: i32, height: i32, color: Color);
    pub fn DrawCircle(centerX: i32, centerY: i32, radius: f32, color: Color);

    // Input handling
    pub fn IsKeyDown(key: i32) -> bool;

    // Timing
    pub fn GetFrameTime() -> f32;

    // Collision
    pub fn CheckCollisionCircleRec(center: Vector2, radius: f32, rec: Rectangle) -> bool;
}

// 3. DATA STRUCTURES & CONSTANTS
// These must match the layout of the corresponding C structs in Raylib.
// `#[repr(C)]` ensures this.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Vector2 {
    pub x: f32,
    pub y: f32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Rectangle {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

// Common colors
pub const RAYWHITE: Color = Color { r: 245, g: 245, b: 245, a: 255 };
pub const BLACK: Color = Color { r: 0, g: 0, b: 0, a: 255 };
pub const RED: Color = Color { r: 230, g: 41, b: 55, a: 255 };
pub const YELLOW: Color = Color { r: 253, g: 249, b: 0, a: 255 };

// Keyboard keys (these are just integer constants in raylib)
pub const KEY_RIGHT: i32 = 262;
pub const KEY_LEFT: i32 = 263;
pub const KEY_UP: i32 = 264;
pub const KEY_DOWN: i32 = 265;

// 4. REQUIRED BOILERPLATE FOR NO_STD
// Since we are not using `std`, we must provide our own panic handler.
// This function is called when the program panics. Here, we just enter an infinite loop.
#[panic_handler]
pub unsafe fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

// This function is related to stack unwinding. Even with `panic=abort`,
// some toolchains still require its symbol to be present.
#[no_mangle]
pub extern "C" fn rust_eh_personality() {
    loop {}
}

// 5. THE MAIN ENTRY POINT
// We use a C-style `main` function as our entry point.
// `#[no_mangle]` ensures the name is not changed by the compiler.
// `unsafe` is required because we are calling C functions (FFI).
#[no_mangle]
pub unsafe extern "C" fn main(_argc: i32, _argv: *const *const u8) -> i32 {
    // --- Initialization ---
    let screen_width = 800;
    let screen_height = 600;
    let title = b"Chase the Square - no_std raylib\0";

    InitWindow(screen_width, screen_height, title.as_ptr());
    SetTargetFPS(60);

    // Player (square) state
    let mut player_rect = Rectangle {
        x: 100.0,
        y: 100.0,
        width: 50.0,
        height: 50.0,
    };
    let player_speed = 300.0; // pixels per second
    let mut player_color = RAYWHITE;

    // Enemy (ball) state
    let mut enemy_pos = Vector2 {
        x: 400.0,
        y: 300.0,
    };
    let mut enemy_vel = Vector2 { x: 200.0, y: 150.0 };
    let enemy_radius = 25.0;

    // --- Main Game Loop ---
    while !WindowShouldClose() {
        let delta_time = GetFrameTime();

        // --- Update ---
        // Player movement
        if IsKeyDown(KEY_RIGHT) {
            player_rect.x += player_speed * delta_time;
        }
        if IsKeyDown(KEY_LEFT) {
            player_rect.x -= player_speed * delta_time;
        }
        if IsKeyDown(KEY_UP) {
            player_rect.y -= player_speed * delta_time;
        }
        if IsKeyDown(KEY_DOWN) {
            player_rect.y += player_speed * delta_time;
        }

        // Enemy movement
        enemy_pos.x += enemy_vel.x * delta_time;
        enemy_pos.y += enemy_vel.y * delta_time;

        // Bounce enemy off walls
        if enemy_pos.x - enemy_radius <= 0.0 || enemy_pos.x + enemy_radius >= screen_width as f32 {
            enemy_vel.x = -enemy_vel.x;
        }
        if enemy_pos.y - enemy_radius <= 0.0 || enemy_pos.y + enemy_radius >= screen_height as f32 {
            enemy_vel.y = -enemy_vel.y;
        }

        // Collision detection
        if CheckCollisionCircleRec(enemy_pos, enemy_radius, player_rect) {
            player_color = YELLOW;
        } else {
            player_color = RAYWHITE;
        }

        // --- Draw ---
        BeginDrawing();
        ClearBackground(BLACK);

        DrawText(b"Use Arrow Keys to Move\0".as_ptr(), 10, 10, 20, RAYWHITE);
        DrawText(b"Avoid the red ball!\0".as_ptr(), 10, 40, 20, RAYWHITE);

        DrawRectangle(
            player_rect.x as i32,
            player_rect.y as i32,
            player_rect.width as i32,
            player_rect.height as i32,
            player_color,
        );

        DrawCircle(enemy_pos.x as i32, enemy_pos.y as i32, enemy_radius, RED);

        EndDrawing();
    }

    // --- De-Initialization ---
    CloseWindow();

    // Return 0 to indicate success
    0
}
