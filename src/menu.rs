use bevy::prelude::*;
use bevy::ui::Display;
use crate::networking::{ConnectionStatus, NetworkState};
use crate::networking::*;
use rand::Rng;

// Simple system to test if mouse input is working at all
fn test_mouse_input_system(
    mouse_input: Res<ButtonInput<MouseButton>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    windows: Query<&Window>,
) {
    // Check mouse input
    if mouse_input.just_pressed(MouseButton::Left) {
        info!("🖱️ MOUSE TEST: Left button pressed!");
        if let Ok(window) = windows.single() {
            if let Some(cursor_pos) = window.cursor_position() {
                info!("🖱️ MOUSE TEST: Cursor position: {:?}", cursor_pos);
            } else {
                info!("🖱️ MOUSE TEST: No cursor position available");
            }
        }
    }
    
    if mouse_input.just_pressed(MouseButton::Right) {
        info!("🖱️ MOUSE TEST: Right button pressed!");
    }
    
    if mouse_input.just_pressed(MouseButton::Middle) {
        info!("🖱️ MOUSE TEST: Middle button pressed!");
    }
    
    // Check keyboard input to see if ANY input events work
    if keyboard_input.just_pressed(KeyCode::Space) {
        info!("⌨️ KEYBOARD TEST: Space key pressed!");
    }
    
    if keyboard_input.just_pressed(KeyCode::Enter) {
        info!("⌨️ KEYBOARD TEST: Enter key pressed!");
    }
    
    if keyboard_input.just_pressed(KeyCode::Escape) {
        info!("⌨️ KEYBOARD TEST: Escape key pressed!");
    }
    
    // Check if the window has focus
    if let Ok(window) = windows.single() {
        if window.focused {
            // Only log this occasionally to avoid spam
            static mut LAST_FOCUS_LOG: f64 = 0.0;
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs_f64();
            unsafe {
                if now - LAST_FOCUS_LOG > 5.0 { // Log every 5 seconds
                    info!("🔍 WINDOW STATUS: Window has focus, cursor in window: {:?}", window.cursor_position().is_some());
                    LAST_FOCUS_LOG = now;
                }
            }
        } else {
            info!("⚠️ WINDOW STATUS: Window does NOT have focus!");
        }
    }
}

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app
            .init_resource::<AppState>()
            .init_resource::<MenuState>()
            .add_systems(Startup, setup_menu)
            .add_systems(Update, (
                test_mouse_input_system,
                handle_menu_buttons,
                handle_menu_keyboard,
                update_connection_status,
                animate_menu_title,
                update_button_visibility,
                update_peer_list,
                handle_peer_selection,
                manage_menu_ui_state,
                update_game_status_text,
            ));
    }
}

#[derive(Resource, Default)]
pub struct AppState {
    pub current: AppScreen,
}

#[derive(Default, PartialEq)]
pub enum AppScreen {
    #[default]
    Menu,
    Game,
}

#[derive(Resource, Default)]
pub struct MenuState {
    pub screen: MenuScreen,
    pub connection_attempt: bool,
    pub peer_list: Vec<String>,
    pub transition_to_game: bool,
}

#[derive(Default, PartialEq, Debug, Clone)]
pub enum MenuScreen {
    #[default]
    Main,
    JoinLobby,
    Game,
}

// UI Components
#[derive(Component)]
pub struct MenuUI;

#[derive(Component)]
pub struct MenuTitle;

#[derive(Component)]
pub struct HostButton;

#[derive(Component)]
pub struct JoinButton;

#[derive(Component)]
pub struct PeerListContainer;

#[derive(Component)]
pub struct PeerListItem;

#[derive(Component)]
pub struct BackButton;

#[derive(Component)]
pub struct DisconnectButton;

#[derive(Component)]
pub struct StatusText;

#[derive(Component)]
pub struct StartPlayingButton;

#[derive(Component)]
pub struct MenuCamera;

#[derive(Component)]
pub struct AnimatedMenuTitle {
    timer: Timer,
}

fn setup_menu(mut commands: Commands) {
    // Setup 2D camera for menu UI with explicit order to avoid conflicts
    commands.spawn((
        Camera2d,
        Camera {
            order: -1, // Menu camera gets lower priority to avoid conflicts with any default cameras
            ..default()
        },
        MenuCamera, // Add marker component for cleanup
    ));
    
    // Initial setup - create the main menu
    create_main_menu(&mut commands);
}

fn handle_menu_buttons(
    mut interaction_query: Query<
        (&Interaction, &mut BackgroundColor, Option<&HostButton>, Option<&JoinButton>, Option<&BackButton>, Option<&DisconnectButton>, Option<&StartPlayingButton>),
        With<Button>,
    >,
    button_query: Query<Entity, With<Button>>,
    all_start_buttons: Query<Entity, With<StartPlayingButton>>,
    menu_ui_query: Query<Entity, With<MenuUI>>,
    menu_camera_query: Query<Entity, With<MenuCamera>>,
    mut menu_state: ResMut<MenuState>,
    mut network_state: ResMut<NetworkState>,
    mut server_state: ResMut<ServerState>,
    mut commands: Commands,
    mouse_button_input: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
) {
    // DEBUG: Log button system activity
    let button_count = button_query.iter().count();
    let interaction_count = interaction_query.iter().count();
    let start_button_count = all_start_buttons.iter().count();
    
    // Mouse input debugging
    if mouse_button_input.just_pressed(MouseButton::Left) {
        info!("🖱️ MOUSE DEBUG: Left mouse button PRESSED detected!");
    }
    if mouse_button_input.pressed(MouseButton::Left) {
        info!("🖱️ MOUSE DEBUG: Left mouse button held down");
    }
    if mouse_button_input.just_released(MouseButton::Left) {
        info!("🖱️ MOUSE DEBUG: Left mouse button RELEASED detected!");
    }
    
    // Try to get cursor position
    if let Ok(window) = windows.get_single() {
        if let Some(cursor_pos) = window.cursor_position() {
            if mouse_button_input.just_pressed(MouseButton::Left) {
                info!("🖱️ CURSOR POSITION: x={:.1}, y={:.1}", cursor_pos.x, cursor_pos.y);
            }
        }
    }
    
    // Count interactions by type for debugging
    let mut pressed_count = 0;
    let mut hovered_count = 0; 
    let mut none_count = 0;
    
    for (interaction, _, _, _, _, _, _) in &interaction_query {
        match *interaction {
            Interaction::Pressed => pressed_count += 1,
            Interaction::Hovered => hovered_count += 1,
            Interaction::None => none_count += 1,
        }
    }
    
    info!("🔘 HANDLE_MENU_BUTTONS: System called - Total buttons: {}, All interactions: {}, START buttons: {}", button_count, interaction_count, start_button_count);
    info!("🔘 INTERACTION BREAKDOWN: Pressed: {}, Hovered: {}, None: {}", pressed_count, hovered_count, none_count);
    
    if pressed_count > 0 {
        info!("🔘 HANDLE_MENU_BUTTONS: Processing {} PRESSED button interactions", pressed_count);
    }
    
    // Also check if we have START buttons but no interactions (potential issue)
    if start_button_count > 0 && pressed_count == 0 {
        info!("⚠️ POTENTIAL ISSUE: {} START buttons present but 0 PRESSED interactions detected", start_button_count);
    }

    for (interaction, mut color, host_btn, join_btn, back_btn, disconnect_btn, start_playing_btn) in &mut interaction_query {
        // Enhanced logging for debugging
        let button_type = if host_btn.is_some() { "HOST" }
            else if join_btn.is_some() { "JOIN" }
            else if back_btn.is_some() { "BACK" }
            else if disconnect_btn.is_some() { "DISCONNECT" }
            else if start_playing_btn.is_some() { "START_PLAYING" }
            else { "UNKNOWN" };
        
        // Only log and process PRESSED interactions to avoid spam
        if matches!(*interaction, Interaction::Pressed) {
            info!("🔘 HANDLE_MENU_BUTTONS: Processing {} button with interaction: {:?}", button_type, interaction);
        }
        
        match *interaction {
            Interaction::Pressed => {
                info!("✅ BUTTON PRESSED: {} button was clicked!", button_type);
                if host_btn.is_some() {
                    // Start hosting
                    info!("🏠 HOST BUTTON CLICKED: Starting host mode...");
                    match start_hosting() {
                        Ok(port) => {
                            server_state.port = port;
                            server_state.is_running = true;  // Set is_running to true when hosting starts
                            info!("📋 SERVER_STATE: Set server_state.port = {}, is_running = true", port);
                            network_state.connection_status = ConnectionStatus::Hosting;
                            info!("✅ SUCCESS: Host button click completed - Hosting on port {}", port);
                        }
                        Err(e) => {
                            error!("❌ Failed to start hosting: {}", e);
                            network_state.connection_status = ConnectionStatus::Failed(e.to_string());
                        }
                    }
                } else if join_btn.is_some() {
                    // Show join lobby and start discovery
                    info!("🔍 JOIN BUTTON CLICKED! Entering join lobby and starting peer discovery...");
                    menu_state.screen = MenuScreen::JoinLobby;
                    network_state.connection_status = ConnectionStatus::Discovering;
                    info!("🔍 Connection status set to: {:?}", network_state.connection_status);
                } else if back_btn.is_some() {
                    // Back to main menu
                    info!("⬅️ BACK BUTTON CLICKED! Returning to main menu...");
                    menu_state.screen = MenuScreen::Main;
                    info!("⬅️ Menu screen set to: {:?}", menu_state.screen);
                } else if disconnect_btn.is_some() {
                    // Disconnect from current session
                    info!("🚪 Disconnecting from session...");
                    leave_game(); // Call networking disconnect function
                    network_state.connection_status = ConnectionStatus::Disconnected;
                    server_state.port = 0;
                    server_state.is_running = false;
                    server_state.player_count = 0;
                    network_state.discovered_peers.clear();
                    network_state.connected_players.clear();
                    menu_state.screen = MenuScreen::Main;
                    info!("✅ Successfully disconnected");
                } else if start_playing_btn.is_some() {
                    // Start the actual game session with enhanced multiplayer functionality
                    info!("🚀 START PLAYING BUTTON CLICKED! Starting multiplayer game session...");
                    
                    // Check if we have enough players
                    let total_players = network_state.connected_players.len() + 1; // +1 for local player
                    
                    if total_players < crate::game::MIN_PLAYERS {
                        warn!("⚠️ Not enough players to start game! Need at least {}, have {}", 
                            crate::game::MIN_PLAYERS, total_players);
                        return;
                    }
                    
                    // Update the game state to indicate game has started
                    network_state.game_started = true;
                    
                    // Start the game session using the new system
                    info!("🎮 Starting game session with {} players", total_players);
                    
                    // Select random seeker
                    let mut all_player_ids: Vec<u64> = network_state.connected_players.keys().copied().collect();
                    all_player_ids.push(network_state.local_player_id); // Add local player
                    
                    if !all_player_ids.is_empty() {
                        let mut rng = rand::thread_rng();
                        let seeker_index = rng.gen_range(0..all_player_ids.len());
                        let seeker_id = all_player_ids[seeker_index];
                        
                        // Start the game session
                        crate::networking::start_game_session(seeker_id);
                        info!("🎯 Game started! Player {} is the seeker", seeker_id);
                        
                        // Transition to game view
                        commands.spawn((
                            Camera3d::default(),
                            Camera { order: 1, ..default() },
                            Transform::from_xyz(0.0, 20.0, 30.0).looking_at(Vec3::ZERO, Vec3::Y),
                        ));
                        
                        // Clean up menu UI
                        for entity in menu_camera_query.iter() {
                            commands.entity(entity).despawn();
                        }
                        for entity in menu_ui_query.iter() {
                            commands.entity(entity).despawn();
                        }
                        
                        info!("🎮 Transitioned to game view");
                    }
                    
                    // Broadcast game start message to all connected peers (legacy support)
                    if let Ok(socket_guard) = GAME_SOCKET.lock() {
                        if let Some(socket) = socket_guard.as_ref() {
                            let start_msg = "LUKAA_MARI_GAME_START:Starting";
                            for (peer_id, address) in &network_state.discovered_peers {
                                if let Ok(addr) = address.parse::<std::net::SocketAddr>() {
                                    let game_addr = std::net::SocketAddr::new(addr.ip(), 7880);
                                    if let Err(e) = socket.send_to(start_msg.as_bytes(), game_addr) {
                                        warn!("Failed to send game start to {}: {}", peer_id, e);
                                    } else {
                                        info!("📤 Sent GAME_START message to peer {} at {}", peer_id, game_addr);
                                    }
                                }
                            }
                        }
                    }
                    
                    // Transition to actual gameplay (hide menu UI and start game)
                    info!("� Transitioning from menu to active gameplay...");
                    menu_state.screen = MenuScreen::Game;
                    
                    // Clear ALL menu UI to transition to actual gameplay
                    for entity in menu_ui_query.iter() {
                        commands.entity(entity).despawn_recursive();
                    }
                    
                    // Despawn menu camera to avoid ambiguity
                    for camera_entity in menu_camera_query.iter() {
                        commands.entity(camera_entity).despawn_recursive();
                        info!("🔧 Despawned menu camera to avoid ambiguity");
                    }
                    
                    // Setup the actual game world
                    setup_actual_game_world(&mut commands);
                    
                    info!("🎮 Game world setup complete - players are now in active 3D gameplay!");
                    
                    info!("�🎮 Game starting - players are now in active gameplay!");
                    info!("🎯 Hide and seek game begins - move with WASD, hide with H!");
                    info!("⏰ Game is now active - players can move and interact");
                    info!("✅ Menu UI cleared - game should now be active without menu overlay");
                }
            }
            Interaction::Hovered => {
                if host_btn.is_some() {
                    *color = BackgroundColor(Color::srgb(0.3, 0.8, 0.3)); // Lighter green
                } else if join_btn.is_some() {
                    *color = BackgroundColor(Color::srgb(0.3, 0.3, 0.8)); // Lighter blue
                } else if back_btn.is_some() {
                    *color = BackgroundColor(Color::srgb(0.8, 0.3, 0.3)); // Light red
                } else if disconnect_btn.is_some() {
                    *color = BackgroundColor(Color::srgb(0.9, 0.3, 0.3)); // Lighter red
                } else if start_playing_btn.is_some() {
                    *color = BackgroundColor(Color::srgb(0.3, 0.8, 0.3)); // Lighter green
                }
            }
            Interaction::None => {
                if host_btn.is_some() {
                    *color = BackgroundColor(Color::srgb(0.2, 0.7, 0.2)); // Green
                } else if join_btn.is_some() {
                    *color = BackgroundColor(Color::srgb(0.2, 0.2, 0.7)); // Blue
                } else if back_btn.is_some() {
                    *color = BackgroundColor(Color::srgb(0.7, 0.2, 0.2)); // Red
                } else if disconnect_btn.is_some() {
                    *color = BackgroundColor(Color::srgb(0.7, 0.2, 0.2)); // Red
                } else if start_playing_btn.is_some() {
                    *color = BackgroundColor(Color::srgb(0.2, 0.7, 0.2)); // Green
                }
            }
        }
    }
}

fn handle_menu_keyboard(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut menu_state: ResMut<MenuState>,
    mut network_state: ResMut<NetworkState>,
    mut commands: Commands,
) {
    // If game is active, handle game-specific keys
    if network_state.game_started {
        if keyboard.just_pressed(KeyCode::Escape) {
            info!("🚪 ESC pressed - exiting game back to menu...");
            network_state.game_started = false;
            network_state.connection_status = ConnectionStatus::Disconnected;
            menu_state.screen = MenuScreen::Main;
            info!("✅ Game exited - returning to main menu");
        }
        return;
    }
    
    if menu_state.screen == MenuScreen::Main {
        if keyboard.just_pressed(KeyCode::KeyH) {
            // Host game
            info!("Starting host mode via keyboard...");
            if let Ok(_) = start_hosting() {
                menu_state.screen = MenuScreen::Game;
                transition_to_game(&mut commands);
            }
        } else if keyboard.just_pressed(KeyCode::KeyJ) {
            // Show join lobby
            menu_state.screen = MenuScreen::JoinLobby;
            show_join_lobby(&mut commands);
        }
    } else if menu_state.screen == MenuScreen::JoinLobby {
        if keyboard.just_pressed(KeyCode::Escape) {
            // Back to main menu
            menu_state.screen = MenuScreen::Main;
            show_main_menu(&mut commands);
        }
    }
}

fn update_connection_status(
    network_state: Res<NetworkState>,
    server_state: Res<ServerState>,
    mut status_query: Query<&mut Text, With<StatusText>>,
    mut menu_state: ResMut<MenuState>,
    mut commands: Commands,
) {
    if let Ok(mut text) = status_query.single_mut() {
        match menu_state.screen {
            MenuScreen::Main => {
                let peer_count = network_state.discovered_peers.len();
                let status = match &network_state.connection_status {
                    ConnectionStatus::Hosting => {
                        if server_state.port > 0 {
                            format!("🏠 HOSTING GAME on port {} - Waiting for players to join...", server_state.port)
                        } else {
                            "🏠 HOSTING GAME - Waiting for players to join...".to_string()
                        }
                    }
                    ConnectionStatus::Connected => {
                        // Don't automatically transition to game - let user control with START PLAYING button
                        info!("✅ Player connected! Ready to start game when user clicks START PLAYING");
                        "✅ CONNECTED - Ready to start! Click START PLAYING when ready.".to_string()
                    }
                    ConnectionStatus::Connecting => {
                        "🔗 CONNECTING - Joining game...".to_string()
                    }
                    ConnectionStatus::Discovering => {
                        "🔍 Discovering games...".to_string()
                    }
                    ConnectionStatus::Disconnected => {
                        if peer_count > 0 {
                            "🎮 Games found! Press JOIN GAME to see available games.".to_string()
                        } else {
                            "Welcome to Lukaa Mari!\nPress HOST GAME to start a new game or JOIN GAME to find existing games.\nKeyboard: H = Host, J = Join".to_string()
                        }
                    }
                    ConnectionStatus::Failed(_err) => {
                        "❌ Connection failed. Please try again.".to_string()
                    }
                };
                **text = status;
            }
            MenuScreen::JoinLobby => {
                let peer_count = network_state.discovered_peers.len();
                if peer_count > 0 {
                    **text = format!("🎮 Found {} available games:\nClick on a game to join or press ESCAPE to go back.", peer_count);
                } else {
                    **text = "🔍 Searching for games...\nPress ESCAPE to go back to main menu.".to_string();
                }
            }
            MenuScreen::Game => {
                let player_count = network_state.connected_players.len() + 1; // +1 for local player
                let role = if network_state.discovered_peers.is_empty() {
                    "🏠 HOST"
                } else {
                    "🤝 PLAYER"
                };
                **text = format!("🎮 {} - {} Connected Players\n🎯 Hide and Seek Game Active!\n\n🏃 WASD: Move | SHIFT: Run | H: Hide", 
                    role, player_count);
            }
        }
    }
}

fn animate_menu_title(
    time: Res<Time>,
    mut title_query: Query<(&mut AnimatedMenuTitle, &mut TextColor), With<MenuTitle>>,
) {
    for (mut animated_title, mut text_color) in title_query.iter_mut() {
        animated_title.timer.tick(time.delta());
        
        if animated_title.timer.finished() {
            let pulse = (time.elapsed_secs() * 2.0).sin() * 0.5 + 0.5;
            let golden_intensity = 0.7 + pulse * 0.3;
            *text_color = TextColor(Color::srgb(1.0, golden_intensity, 0.2));
            
            info!("Animating menu title with pulse: {}", pulse);
        }
    }
}

fn update_button_visibility(
    mut host_buttons: Query<&mut Node, (With<HostButton>, Without<JoinButton>, Without<DisconnectButton>, Without<StartPlayingButton>)>,
    mut join_buttons: Query<&mut Node, (With<JoinButton>, Without<HostButton>, Without<DisconnectButton>, Without<StartPlayingButton>)>,
    mut disconnect_buttons: Query<&mut Node, (With<DisconnectButton>, Without<HostButton>, Without<JoinButton>, Without<StartPlayingButton>)>,
    mut start_playing_buttons: Query<&mut Node, (With<StartPlayingButton>, Without<HostButton>, Without<JoinButton>, Without<DisconnectButton>)>,
    network_state: Option<Res<NetworkState>>,
    server_state: Option<Res<ServerState>>,
) {
    // If no network state yet, show host/join buttons and hide disconnect/start playing
    let connection_status = network_state
        .as_ref()
        .map(|state| &state.connection_status)
        .unwrap_or(&ConnectionStatus::Disconnected);
    
    let connected_players = network_state
        .as_ref()
        .map(|state| state.connected_players.len())
        .unwrap_or(0);
    
    let is_hosting = server_state
        .as_ref()
        .map(|state| state.is_running)
        .unwrap_or(false);
    
    // DEBUG: Log button visibility system activity
    info!("👁️ BUTTON_VISIBILITY: Status: {:?}, Players: {}, Hosting: {}", 
          connection_status, connected_players, is_hosting);
    
    match connection_status {
        ConnectionStatus::Disconnected => {
            // Show host and join buttons, hide disconnect and start playing
            for mut node in host_buttons.iter_mut() {
                node.display = Display::Flex;
            }
            for mut node in join_buttons.iter_mut() {
                node.display = Display::Flex;
            }
            for mut node in disconnect_buttons.iter_mut() {
                node.display = Display::None;
            }
            for mut node in start_playing_buttons.iter_mut() {
                node.display = Display::None;
            }
        }
        ConnectionStatus::Hosting => {
            // Hide host and join buttons, show disconnect
            for mut node in host_buttons.iter_mut() {
                node.display = Display::None;
            }
            for mut node in join_buttons.iter_mut() {
                node.display = Display::None;
            }
            for mut node in disconnect_buttons.iter_mut() {
                node.display = Display::Flex;
            }
            // Show start playing button when hosting (AI players are available)
            for mut node in start_playing_buttons.iter_mut() {
                node.display = Display::Flex;
            }
        }
        ConnectionStatus::Connected => {
            // Hide host and join buttons, show disconnect
            for mut node in host_buttons.iter_mut() {
                node.display = Display::None;
            }
            for mut node in join_buttons.iter_mut() {
                node.display = Display::None;
            }
            for mut node in disconnect_buttons.iter_mut() {
                node.display = Display::Flex;
            }
            // Show start playing button if we're hosting (regardless of player count)
            let start_visible = is_hosting;
            info!("🔴 CONNECTED STATE: is_hosting={}, start_visible={}", is_hosting, start_visible);
            for mut node in start_playing_buttons.iter_mut() {
                node.display = if is_hosting { Display::Flex } else { Display::None };
            }
        }
        _ => {
            // Hide host and join buttons, show disconnect, hide start playing for other states
            for mut node in host_buttons.iter_mut() {
                node.display = Display::None;
            }
            for mut node in join_buttons.iter_mut() {
                node.display = Display::None;
            }
            for mut node in disconnect_buttons.iter_mut() {
                node.display = Display::Flex;
            }
            for mut node in start_playing_buttons.iter_mut() {
                node.display = Display::None;
            }
        }
    }
}

fn create_main_menu(commands: &mut Commands) {
    info!("Creating main menu UI");

    // Main menu container
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.1, 0.1, 0.2, 0.95)), // Dark blue semi-transparent background
        MenuUI,
    )).with_children(|parent| {
        // Animated title
        parent.spawn((
            Node {
                margin: UiRect::bottom(Val::Px(50.0)),
                padding: UiRect::all(Val::Px(20.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)),
            BorderRadius::all(Val::Px(15.0)),
        )).with_children(|title_parent| {
            title_parent.spawn((
                Text::new("🏠 LUKAA MARI 🏠\nHide and Seek"),
                TextFont {
                    font_size: 48.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.8, 0.2)), // Golden color
                TextLayout::new_with_justify(JustifyText::Center),
                MenuTitle,
                AnimatedMenuTitle { timer: Timer::from_seconds(2.0, TimerMode::Repeating) },
            ));
        });

        // Menu buttons container
        parent.spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(20.0),
                ..default()
            },
        )).with_children(|buttons_parent| {
            // Host Game button
            buttons_parent.spawn((
                Button,
                Node {
                    width: Val::Px(300.0),
                    height: Val::Px(60.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.2, 0.7, 0.2)), // Green
                BorderRadius::all(Val::Px(10.0)),
                HostButton,
            )).with_children(|button_parent| {
                button_parent.spawn((
                    Text::new("🏠 HOST GAME"),
                    TextFont { font_size: 24.0, ..default() },
                    TextColor(Color::WHITE),
                ));
            });

            // Join Game button
            buttons_parent.spawn((
                Button,
                Node {
                    width: Val::Px(300.0),
                    height: Val::Px(60.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.2, 0.2, 0.7)), // Blue
                BorderRadius::all(Val::Px(10.0)),
                JoinButton,
            )).with_children(|button_parent| {
                button_parent.spawn((
                    Text::new("🤝 JOIN GAME"),
                    TextFont { font_size: 24.0, ..default() },
                    TextColor(Color::WHITE),
                ));
            });

            // Start Playing button (only visible when hosting with connected players)
            buttons_parent.spawn((
                Button,
                Node {
                    width: Val::Px(300.0),
                    height: Val::Px(60.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    display: Display::None, // Start hidden
                    ..default()
                },
                BackgroundColor(Color::srgb(0.8, 0.4, 0.0)), // Orange
                BorderRadius::all(Val::Px(10.0)),
                StartPlayingButton,
            )).with_children(|button_parent| {
                button_parent.spawn((
                    Text::new("🚀 START PLAYING"),
                    TextFont { font_size: 24.0, ..default() },
                    TextColor(Color::WHITE),
                ));
            });

            // Disconnect button
            buttons_parent.spawn((
                Button,
                Node {
                    width: Val::Px(300.0),
                    height: Val::Px(60.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.7, 0.2, 0.2)), // Red
                BorderRadius::all(Val::Px(10.0)),
                Visibility::Hidden, // Start hidden
                DisconnectButton,
            )).with_children(|button_parent| {
                button_parent.spawn((
                    Text::new("🚪 DISCONNECT"),
                    TextFont { font_size: 24.0, ..default() },
                    TextColor(Color::WHITE),
                ));
            });
        });

        // Status text
        parent.spawn((
            Node {
                margin: UiRect::top(Val::Px(30.0)),
                padding: UiRect::all(Val::Px(15.0)),
                max_width: Val::Px(600.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)),
            BorderRadius::all(Val::Px(8.0)),
        )).with_children(|status_parent| {
            status_parent.spawn((
                Text::new("Welcome to Lukaa Mari!\nChoose an option to start playing."),
                TextFont { font_size: 16.0, ..default() },
                TextColor(Color::WHITE),
                TextLayout::new_with_justify(JustifyText::Center),
                StatusText,
            ));
        });
    });
}

fn create_join_lobby_ui(commands: &mut Commands) {
    info!("🏗️ CREATE_JOIN_LOBBY_UI: Starting to create join lobby UI");

    // Join lobby container
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.1, 0.1, 0.2, 0.95)),
        MenuUI,
    )).with_children(|parent| {
        // Title
        parent.spawn((
            Node {
                margin: UiRect::bottom(Val::Px(30.0)),
                padding: UiRect::all(Val::Px(20.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)),
            BorderRadius::all(Val::Px(15.0)),
        )).with_children(|title_parent| {
            title_parent.spawn((
                Text::new("🤝 JOIN GAME\nAvailable Games"),
                TextFont {
                    font_size: 36.0,
                    ..default()
                },
                TextColor(Color::srgb(0.2, 0.8, 1.0)), // Light blue
                TextLayout::new_with_justify(JustifyText::Center),
            ));
        });

        // Peer list container
        parent.spawn((
            Node {
                width: Val::Px(600.0),  // Fixed width
                min_height: Val::Px(300.0),  // Minimum height
                max_height: Val::Px(500.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(15.0),
                overflow: Overflow::scroll_y(),
                padding: UiRect::all(Val::Px(20.0)),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.1, 0.1, 0.1, 0.8)),  // More visible background
            BorderColor(Color::srgb(0.3, 0.6, 0.9)),  // Blue border
            BorderRadius::all(Val::Px(10.0)),
            PeerListContainer,
        ));

        // Back button
        parent.spawn((
            Button,
            Node {
                width: Val::Px(200.0),
                height: Val::Px(50.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                margin: UiRect::top(Val::Px(30.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.7, 0.2, 0.2)), // Red
            BorderRadius::all(Val::Px(10.0)),
            BackButton,
        )).with_children(|button_parent| {
            button_parent.spawn((
                Text::new("⬅️ BACK"),
                TextFont { font_size: 20.0, ..default() },
                TextColor(Color::WHITE),
            ));
        });

        // Status text for join lobby
        parent.spawn((
            Node {
                margin: UiRect::top(Val::Px(20.0)),
                padding: UiRect::all(Val::Px(15.0)),
                max_width: Val::Px(600.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)),
            BorderRadius::all(Val::Px(8.0)),
        )).with_children(|status_parent| {
            status_parent.spawn((
                Text::new("🔍 Searching for games...\nPress BACK to return to main menu."),
                TextFont { font_size: 16.0, ..default() },
                TextColor(Color::WHITE),
                TextLayout::new_with_justify(JustifyText::Center),
                StatusText,
            ));
        });
    });
}

fn show_join_lobby(_commands: &mut Commands) {
    // This function is no longer needed - UI management is handled by manage_menu_ui_state
    info!("show_join_lobby called - UI management now handled by manage_menu_ui_state");
}

fn show_main_menu(_commands: &mut Commands) {
    // Clear existing UI and show main menu
    info!("Showing main menu...");
}

fn transition_to_game(commands: &mut Commands) {
    // Clear menu UI and setup game UI
    info!("Transitioning to game screen...");
    
    // Create game UI
    create_game_ui(commands);
}

fn create_game_ui(commands: &mut Commands) {
    info!("Creating responsive game UI");

    // Game UI container
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::all(Val::Px(20.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.05, 0.1, 0.15, 0.95)), // Dark blue-gray background
        MenuUI, // Use same marker for easy cleanup
    )).with_children(|parent| {
        // Top section - Game title and status
        parent.spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                margin: UiRect::bottom(Val::Px(20.0)),
                ..default()
            },
        )).with_children(|top_parent| {
            // Game title
            top_parent.spawn((
                Text::new("🎮 LUKAA MARI - MULTIPLAYER GAME 🎮"),
                TextFont { font_size: 36.0, ..default() },
                TextColor(Color::srgb(1.0, 0.8, 0.2)), // Golden color
                TextLayout::new_with_justify(JustifyText::Center),
                Node {
                    margin: UiRect::bottom(Val::Px(10.0)),
                    ..default()
                },
            ));

            // Dynamic status text (will be updated by update_game_status system)
            top_parent.spawn((
                Text::new("🔗 Connected! Game starting..."),
                TextFont { font_size: 18.0, ..default() },
                TextColor(Color::srgb(0.8, 1.0, 0.8)), // Light green
                TextLayout::new_with_justify(JustifyText::Center),
                StatusText, // Mark for dynamic updates
            ));
        });

        // Middle section - Game area placeholder
        parent.spawn((
            Node {
                width: Val::Percent(80.0),
                height: Val::Percent(60.0),
                border: UiRect::all(Val::Px(2.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.1, 0.2, 0.1, 0.8)), // Dark green game area
            BorderColor(Color::srgb(0.4, 0.7, 0.4)),
        )).with_children(|game_area| {
            game_area.spawn((
                Text::new("🏘️ GAME WORLD\n\n🎯 Hide and Seek Game\n\n👥 Players connected - Game ready!\n\n🎮 Use WASD to move\n🏃 Use SHIFT to run\n🫥 Use H to hide"),
                TextFont { font_size: 16.0, ..default() },
                TextColor(Color::srgb(0.9, 0.9, 0.9)),
                TextLayout::new_with_justify(JustifyText::Center),
            ));
        });

        // Bottom section - Controls and buttons
        parent.spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceEvenly,
                width: Val::Percent(100.0),
                ..default()
            },
        )).with_children(|bottom_parent| {
            // Start Game button (enabled for multiplayer)
            bottom_parent.spawn((
                Button,
                Node {
                    width: Val::Px(200.0),
                    height: Val::Px(50.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.2, 0.7, 0.2)), // Green - enabled
                BorderRadius::all(Val::Px(8.0)),
                StartPlayingButton, // Add component marker
            )).with_children(|button_parent| {
                button_parent.spawn((
                    Text::new("🚀 START PLAYING"),
                    TextFont { font_size: 18.0, ..default() },
                    TextColor(Color::WHITE),
                ));
            });

            // Back to Menu button
            bottom_parent.spawn((
                Button,
                Node {
                    width: Val::Px(200.0),
                    height: Val::Px(50.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.7, 0.2, 0.2)), // Red
                BorderRadius::all(Val::Px(8.0)),
                BackButton, // Reuse the back button component
            )).with_children(|button_parent| {
                button_parent.spawn((
                    Text::new("🏠 LEAVE GAME"),
                    TextFont { font_size: 18.0, ..default() },
                    TextColor(Color::WHITE),
                ));
            });

            // Connection info (will be updated dynamically)
            bottom_parent.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(Val::Px(15.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)),
                BorderRadius::all(Val::Px(8.0)),
            )).with_children(|info_parent| {
                info_parent.spawn((
                    Text::new("📡 CONNECTION INFO"),
                    TextFont { font_size: 12.0, ..default() },
                    TextColor(Color::srgb(0.8, 0.8, 1.0)),
                    Node {
                        margin: UiRect::bottom(Val::Px(5.0)),
                        ..default()
                    },
                ));
                info_parent.spawn((
                    Text::new("🌐 Status: Connected\n� Players: 2\n🎮 Ready to play!"),
                    TextFont { font_size: 10.0, ..default() },
                    TextColor(Color::srgb(0.7, 0.7, 0.7)),
                    TextLayout::new_with_justify(JustifyText::Center),
                ));
            });
        });
    });
}

fn create_game_hud(commands: &mut Commands) {
    info!("Creating minimal game HUD - game is active!");

    // Minimal HUD overlay for active game
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::all(Val::Px(20.0)),
            ..default()
        },
        BackgroundColor(Color::NONE), // Transparent - don't block game view
        MenuUI, // Mark for cleanup if needed
    )).with_children(|parent| {
        // Top HUD - minimal game status
        parent.spawn((
            Node {
                padding: UiRect::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7)), // Semi-transparent black
            BorderRadius::all(Val::Px(5.0)),
        )).with_children(|top_hud| {
            top_hud.spawn((
                Text::new("🎮 LUKAA MARI - GAME ACTIVE! 🎮\n🏃 WASD: Move | SHIFT: Run | H: Hide | ESC: Exit"),
                TextFont { font_size: 16.0, ..default() },
                TextColor(Color::WHITE),
                TextLayout::new_with_justify(JustifyText::Center),
            ));
        });

        // Bottom HUD - simple instructions
        parent.spawn((
            Node {
                padding: UiRect::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)), // Less opacity
            BorderRadius::all(Val::Px(5.0)),
        )).with_children(|bottom_hud| {
            bottom_hud.spawn((
                Text::new("🎯 Hide and Seek is Active - Find the best hiding spots!"),
                TextFont { font_size: 14.0, ..default() },
                TextColor(Color::srgb(0.8, 1.0, 0.8)), // Light green
                TextLayout::new_with_justify(JustifyText::Center),
            ));
        });
    });
}

fn update_peer_list(
    mut commands: Commands,
    network_state: Res<NetworkState>,
    menu_state: Res<MenuState>,
    peer_container_query: Query<Entity, With<PeerListContainer>>,
    peer_items_query: Query<Entity, With<PeerListItem>>,
) {
    // Only update peer list when in join lobby - but less verbose logging
    if menu_state.screen != MenuScreen::JoinLobby {
        return;
    }
    
    // Only rebuild UI if peer list has changed
    let current_peer_count = peer_items_query.iter().count();
    let discovered_peer_count = network_state.discovered_peers.len();
    
    // Log only when there are changes or every 60 frames
    if current_peer_count != discovered_peer_count {
        info!("🔄 UPDATE_PEER_LIST: Peer count changed from {} to {} - rebuilding UI", 
            current_peer_count, discovered_peer_count);
        
        // Clear existing peer items
        for peer_item in peer_items_query.iter() {
            commands.entity(peer_item).despawn();
        }

        // Find the peer list container
        if let Ok(container) = peer_container_query.single() {
            info!("🎯 UPDATE_PEER_LIST: Found peer list container, updating UI");
            commands.entity(container).with_children(|parent| {
            if network_state.discovered_peers.is_empty() {
                info!("🎯 UPDATE_PEER_LIST: No peers, showing 'no games found' message");
                // Show "no games found" message
                parent.spawn((
                    Node {
                        width: Val::Px(400.0),
                        height: Val::Px(80.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        margin: UiRect::all(Val::Px(10.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.3, 0.3, 0.3, 0.5)),
                    BorderRadius::all(Val::Px(8.0)),
                )).with_children(|item_parent| {
                    item_parent.spawn((
                        Text::new("🔍 No games found yet...\nStill searching..."),
                        TextFont { font_size: 18.0, ..default() },
                        TextColor(Color::srgb(0.8, 0.8, 0.8)),
                        TextLayout::new_with_justify(JustifyText::Center),
                    ));
                });
            } else {
                info!("🎯 UPDATE_PEER_LIST: Creating {} peer list items", network_state.discovered_peers.len());
                // Show discovered peers as clickable items
                for (peer_id, address) in &network_state.discovered_peers {
                    info!("🎯 UPDATE_PEER_LIST: Creating peer item for {} at {}", peer_id, address);
                    parent.spawn((
                        Button,
                        Node {
                            width: Val::Px(400.0),
                            height: Val::Px(80.0),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            padding: UiRect::all(Val::Px(15.0)),
                            margin: UiRect::all(Val::Px(5.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.2, 0.6, 0.8)), // Light blue
                        BorderRadius::all(Val::Px(8.0)),
                        PeerListItem,
                        PeerInfo {
                            peer_id: peer_id.clone(),
                            address: address.clone(),
                        },
                    )).with_children(|item_parent| {
                        // Left side - game info
                        item_parent.spawn((
                            Node {
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Start,
                                ..default()
                            },
                        )).with_children(|info_parent| {
                            info_parent.spawn((
                                Text::new(format!("🎮 Game Host")),
                                TextFont { font_size: 20.0, ..default() },
                                TextColor(Color::WHITE),
                            ));
                            info_parent.spawn((
                                Text::new(format!("📍 {}", address)),
                                TextFont { font_size: 14.0, ..default() },
                                TextColor(Color::srgb(0.9, 0.9, 0.9)),
                            ));
                        });

                        // Right side - join button indicator
                        item_parent.spawn((
                            Text::new("👆 CLICK TO JOIN"),
                            TextFont { font_size: 16.0, ..default() },
                            TextColor(Color::srgb(1.0, 1.0, 0.2)), // Yellow
                        ));
                    });
                }
            }
        });
        }  // Close the if let Ok(container) = ...
    }  // Close the if current_peer_count != discovered_peer_count
}  // Close the function

fn handle_peer_selection(
    mut interaction_query: Query<
        (&Interaction, &mut BackgroundColor, &PeerInfo), 
        (Changed<Interaction>, With<PeerListItem>)
    >,
    menu_ui_query: Query<Entity, With<MenuUI>>,
    mut menu_state: ResMut<MenuState>,
    mut network_state: ResMut<NetworkState>,
    mut commands: Commands,
) {
    for (interaction, mut color, peer_info) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                info!("🤝 Attempting to join game at {}...", peer_info.address);
                
                // Attempt to join the selected peer
                match join_game(peer_info.address.clone()) {
                    Ok(_) => {
                        network_state.connection_status = ConnectionStatus::Connected;
                        network_state.server_address = peer_info.address.clone();
                        info!("✅ Successfully joined game at {}", peer_info.address);
                        
                        // JOINER: Automatically enter game world immediately
                        info!("🎮 JOINER: Automatically entering game world...");
                        network_state.game_started = true;
                        
                        // Clear menu UI and enter game world directly
                        for entity in menu_ui_query.iter() {
                            commands.entity(entity).despawn_recursive();
                        }
                        
                        // Setup the actual game world for joiner
                        setup_actual_game_world(&mut commands);
                        
                        info!("✅ JOINER: Entered game world automatically!");
                    }
                    Err(e) => {
                        error!("❌ Failed to join game: {}", e);
                        network_state.connection_status = ConnectionStatus::Failed(e.to_string());
                    }
                }
            }
            Interaction::Hovered => {
                *color = BackgroundColor(Color::srgb(0.3, 0.7, 0.9)); // Lighter blue
            }
            Interaction::None => {
                *color = BackgroundColor(Color::srgb(0.2, 0.6, 0.8)); // Original blue
            }
        }
    }
}

#[derive(Component)]
pub struct PeerInfo {
    pub peer_id: String,
    pub address: String,
}

fn manage_menu_ui_state(
    mut commands: Commands,
    menu_state: Res<MenuState>,
    network_state: Res<NetworkState>,
    menu_ui_query: Query<Entity, With<MenuUI>>,
    mut last_screen: Local<MenuScreen>,
) {
    // DEBUG: Log system activity
    info!("🎛️ MANAGE_MENU_UI_STATE: System called - Current: {:?}, Last: {:?}, Game Started: {}", 
          menu_state.screen, *last_screen, network_state.game_started);
    
    // If the game has started, clear menu UI completely and let game systems take over
    if network_state.game_started {
        let ui_count = menu_ui_query.iter().count();
        if ui_count > 0 {
            info!("� GAME STARTED: Clearing ALL menu UI - game world is now active!");
            for entity in menu_ui_query.iter() {
                commands.entity(entity).despawn_recursive();
            }
            info!("✅ Menu UI cleared - full game world should now be active!");
        }
        return;
    }
    
    // Check if the menu screen has changed
    if menu_state.screen != *last_screen {
        info!("🎛️ MANAGE_MENU_UI_STATE: Menu screen changed from {:?} to {:?}", *last_screen, menu_state.screen);
        
        // Clear existing UI
        let ui_count = menu_ui_query.iter().count();
        info!("🎛️ MANAGE_MENU_UI_STATE: Clearing {} existing UI entities", ui_count);
        for entity in menu_ui_query.iter() {
            commands.entity(entity).despawn();
        }
        
        // Create new UI based on current screen
        match menu_state.screen {
            MenuScreen::Main => {
                info!("🎛️ MANAGE_MENU_UI_STATE: Creating main menu UI");
                create_main_menu(&mut commands);
            }
            MenuScreen::JoinLobby => {
                info!("🎛️ MANAGE_MENU_UI_STATE: Creating join lobby UI");
                create_join_lobby_ui(&mut commands);
            }
            MenuScreen::Game => {
                info!("🎛️ MANAGE_MENU_UI_STATE: Creating game UI");
                create_game_ui(&mut commands);
                info!("Switching to game screen");
            }
        }
        
        *last_screen = menu_state.screen.clone();
        info!("🎛️ MANAGE_MENU_UI_STATE: UI transition completed");
    }
}

fn update_game_status_text(
    mut status_text_query: Query<&mut Text, With<StatusText>>,
    network_state: Res<NetworkState>,
    menu_state: Res<MenuState>,
) {
    // Only update when in game screen
    if menu_state.screen != MenuScreen::Game {
        return;
    }

    for mut text in status_text_query.iter_mut() {
        let status_info = if network_state.game_started {
            format!(
                "🎮 GAME ACTIVE!\n👥 Players: {}\n🏃 Use WASD to move, H to hide",
                network_state.connected_players.len() + 1 // +1 for local player
            )
        } else {
            format!(
                "🌐 Status: Connected\n👥 Players: {}\n🎮 Ready to start!",
                network_state.connected_players.len() + 1 // +1 for local player
            )
        };
        
        text.0 = status_info;
    }
}

fn setup_actual_game_world(commands: &mut Commands) {
    info!("🏗️ Setting up actual 3D game world...");
    
    // First, despawn any existing menu cameras to avoid ambiguity
    // Note: We'll handle this in the calling function since we need Query access
    
    // Setup 3D camera for gameplay with different order to avoid conflicts
    commands.spawn((
        Camera3d::default(),
        Camera {
            order: 1, // Different order than menu camera (which uses default 0)
            ..default()
        },
        Transform::from_xyz(0.0, 20.0, 30.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    
    // Setup lighting for the 3D world
    commands.spawn((
        DirectionalLight {
            color: Color::WHITE,
            illuminance: 5000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.5, 0.5, 0.0)),
    ));
    
    // Create a simple ground plane (commented out for now - needs mesh resources)
    // commands.spawn((
    //     Mesh3d(Handle::default()),
    //     MeshMaterial3d(Handle::default()),
    //     Transform::from_translation(Vec3::new(0.0, 0.0, 0.0)),
    // ));
    
    // Add a simple in-game UI overlay
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(15.0),
            left: Val::Px(15.0),
            padding: UiRect::all(Val::Px(10.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)),
        BorderRadius::all(Val::Px(8.0)),
    )).with_children(|parent| {
        parent.spawn((
            Text::new("� LUKAA MARI - GAME ACTIVE! 🏠\nWASD: Move | H: Hide | ESC: Exit Game"),
            TextFont {
                font_size: 18.0,
                ..default()
            },
            TextColor(Color::srgb(1.0, 0.8, 0.2)),
        ));
    });
    
    info!("🌍 3D Game world created!");
    info!("🎮 Use WASD to move around (movement system needs to be added)");
    info!("🏠 Press H to hide (hiding system needs to be added)");
    info!("� Press ESC to exit back to menu");
}
