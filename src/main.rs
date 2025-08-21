use bevy::prelude::*;

mod game;
mod player;
mod world;
mod networking;
mod menu;

use menu::MenuPlugin;
use networking::NetworkingPlugin;
use game::GamePlugin;

// iOS export for the main function
#[cfg(target_os = "ios")]
#[no_mangle]
pub extern "C" fn main_rs(_argc: i32, _argv: *const *const i8) -> i32 {
    main();
    0
}

fn main() {
    // Initialize platform-specific logging
    #[cfg(target_os = "android")]
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info));
    
    #[cfg(target_os = "ios")]
    {
        // iOS logging is handled through the system console
        env_logger::init();
    }
    
    #[cfg(target_arch = "wasm32")]
    {
        // Web browser initialization
        console_error_panic_hook::set_once();
        console_log::init().expect("error initializing log");
    }

    App::new()
        .add_plugins((
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Hide and Seek - Lukaa Mari".to_string(),
                        resolution: (800.0, 600.0).into(),
                        present_mode: bevy::window::PresentMode::AutoVsync,
                        fit_canvas_to_parent: true,
                        prevent_default_event_handling: false,
                        #[cfg(target_arch = "wasm32")]
                        canvas: Some("#bevy".to_owned()),
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
            MenuPlugin,
            NetworkingPlugin,
            // GamePlugin will be added later when we solve the startup conflict
        ))
        .add_systems(Startup, setup_window_icon)
        .add_systems(Update, apply_window_icon)
        .run();
}

fn setup_window_icon(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    // Load the window icon
    let icon_handle: Handle<Image> = asset_server.load("app_icon.png");
    commands.insert_resource(WindowIconHandle {
        handle: icon_handle,
        applied: false,
    });
}

#[derive(Resource)]
struct WindowIconHandle {
    handle: Handle<Image>,
    applied: bool,
}

fn apply_window_icon(
    icon_resource: Option<ResMut<WindowIconHandle>>,
    images: Res<Assets<Image>>,
) {
    if let Some(mut icon_res) = icon_resource {
        if !icon_res.applied {
            if let Some(image) = images.get(&icon_res.handle) {
                // For Bevy 0.16.1, we'll store the icon data for potential future use
                // Note: Window icon setting may require platform-specific implementation
                info!("Desktop app icon loaded successfully: {}x{}", image.width(), image.height());
                
                // Mark as applied to prevent repeated logging
                icon_res.applied = true;
                
                // For now, we'll just log that it's loaded
                // In a full implementation, you might need to use winit directly
                // or wait for Bevy to support window icons in a future version
            }
        }
    }
}
