use bevy::prelude::*;

mod game;
mod player;
mod world;
mod networking;
mod menu;

use menu::MenuPlugin;
use game::GamePlugin;

// iOS export for the main function
#[cfg(target_os = "ios")]
#[unsafe(no_mangle)]
pub extern "C" fn main_rs(_argc: i32, _argv: *const *const i8) -> i32 {
    run_app();
    0
}

// Mobile entry point (used by Android and iOS)
#[cfg(any(target_os = "android", target_os = "ios"))]
#[bevy_main]
fn main() {
    run_app();
}

fn run_app() {
    // Initialize platform-specific logging
    #[cfg(target_os = "android")]
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info));
    
    #[cfg(target_os = "ios")]
    {
        // iOS logging is handled through the system console
        env_logger::init();
    }

    App::new()
        .add_plugins((
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Hide and Seek - Lukaa Mari".to_string(),
                        resolution: (800.0, 600.0).into(),
                        present_mode: bevy::window::PresentMode::AutoVsync,
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
            MenuPlugin,
            networking::NetworkingPlugin,
            // GamePlugin will be added when transitioning from menu
        ))
        .run();
}
