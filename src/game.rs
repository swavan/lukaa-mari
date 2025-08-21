use bevy::prelude::*;
use rand::Rng;
use crate::player::*;
use crate::world::*;
use crate::networking::*;

// Game configuration constants
pub const MIN_PLAYERS: usize = 2;
pub const MAX_PLAYERS: usize = 20;
pub const HIDING_TIME: f32 = 30.0; // 30 seconds to hide
pub const SEEKING_TIME: f32 = 180.0; // 3 minutes to seek

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app
            .add_plugins((
                PlayerPlugin,
                WorldPlugin,
                NetworkingPlugin,
            ))
            .init_resource::<GameState>()
            .add_systems(Startup, setup_game)
                        .add_systems(Update, (
                update_game_state,
                handle_network_controls,
                handle_player_interactions,
                check_win_conditions,
                update_ui,
                monitor_player_count,
                ensure_minimum_players,
                follow_player_camera,
                animate_title,
                crate::networking::update_ai_players,
            ));
    }
}

#[derive(Resource, Default)]
pub struct GameState {
    pub phase: GamePhase,
    pub seeker_id: Option<u64>,
    pub players_found: Vec<u64>,
    pub hiding_time_left: f32,
    pub game_time_left: f32,
    pub total_players: u32,
}

#[derive(Default, PartialEq)]
pub enum GamePhase {
    #[default]
    Lobby,
    Hiding,
    Seeking,
    GameOver,
}

fn setup_game(mut commands: Commands) {
    // Setup 3D camera (handles both 3D and UI in Bevy 0.16)
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 20.0, 30.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    
    // Setup lighting
    commands.spawn((
        DirectionalLight {
            color: Color::WHITE,
            illuminance: 5000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.5, 0.5, 0.0)),
    ));
    
    // Setup animated logo/title with dark background
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(15.0),
            left: Val::Px(15.0),
            padding: UiRect::all(Val::Px(10.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)), // Semi-transparent black background
        BorderRadius::all(Val::Px(8.0)),
    )).with_children(|parent| {
        parent.spawn((
            Text::new("🏠 LUKAA MARI 🏠"),
            TextFont {
                font_size: 48.0,
                ..default()
            },
            TextColor(Color::srgb(1.0, 0.8, 0.2)), // Golden color
            GameTitle,
            AnimatedTitle { timer: Timer::from_seconds(2.0, TimerMode::Repeating) },
        ));
    });
    
    // Setup UI with dark background
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(105.0),
            left: Val::Px(15.0),
            padding: UiRect::all(Val::Px(15.0)),
            max_width: Val::Px(600.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)), // Semi-transparent black background
        BorderRadius::all(Val::Px(8.0)),
    )).with_children(|parent| {
        parent.spawn((
            Text::new("Press SPACE to start game (need 2+ players)\nWASD/Arrows: Move\nH: Hide in house\nF: Tag (if seeker)\nN: Toggle network"),
            TextFont {
                font_size: 16.0,
                ..default()
            },
            TextColor(Color::WHITE),
            GameStatus,
        ));
    });
    
    // Spawn some AI players for testing (but respect max players limit)
    let initial_ai_count = (MAX_PLAYERS - 1).min(3); // -1 for local player, max 3 AI
    for i in 1..=initial_ai_count {
        let position = Vec3::new(
            (i as f32 - 2.0) * 10.0,
            0.5,
            (i as f32 - 2.0) * 8.0,
        );
        crate::networking::spawn_ai_player(&mut commands, (i + 1000) as u64, position);
    }
}

#[derive(Component)]
struct GameTitle;

#[derive(Component)]
struct GameStatus;

#[derive(Component)]
struct AnimatedTitle {
    timer: Timer,
}

fn update_game_state(
    mut game_state: ResMut<GameState>,
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mobile_input: Res<crate::player::MobileInput>,
    mut players: Query<&mut Player>,
) {
    match game_state.phase {
        GamePhase::Lobby => {
            let start_pressed = keyboard.just_pressed(KeyCode::Space) || mobile_input.start_button;
            let player_count = players.iter().count();
            
            if start_pressed && player_count >= MIN_PLAYERS && player_count <= MAX_PLAYERS {
                game_state.phase = GamePhase::Hiding;
                game_state.hiding_time_left = HIDING_TIME;
                game_state.total_players = player_count as u32;
                
                // Reset all players
                for mut player in players.iter_mut() {
                    player.is_seeker = false;
                    player.is_found = false;
                    player.is_hidden = false;
                }
                
                // Select random seeker
                let player_ids: Vec<u64> = players.iter().map(|p| p.id).collect();
                if !player_ids.is_empty() {
                    let mut rng = rand::thread_rng();
                    let seeker_index = rng.gen_range(0..player_ids.len());
                    let seeker_id = player_ids[seeker_index];
                    game_state.seeker_id = Some(seeker_id);
                    
                    // Set the seeker flag
                    for mut player in players.iter_mut() {
                        if player.id == seeker_id {
                            player.is_seeker = true;
                        }
                    }
                }
            }
        }
        GamePhase::Hiding => {
            game_state.hiding_time_left -= time.delta_secs();
            if game_state.hiding_time_left <= 0.0 {
                game_state.phase = GamePhase::Seeking;
                game_state.game_time_left = SEEKING_TIME;
            }
        }
        GamePhase::Seeking => {
            game_state.game_time_left -= time.delta_secs();
            if game_state.game_time_left <= 0.0 {
                game_state.phase = GamePhase::GameOver;
            }
        }
        GamePhase::GameOver => {
            if keyboard.just_pressed(KeyCode::KeyR) {
                game_state.phase = GamePhase::Lobby;
                game_state.seeker_id = None;
                game_state.players_found.clear();
                game_state.hiding_time_left = 0.0;
                game_state.game_time_left = 0.0;
                
                // Reset all players
                for mut player in players.iter_mut() {
                    player.is_seeker = false;
                    player.is_found = false;
                    player.is_hidden = false;
                }
            }
        }
    }
}

fn handle_player_interactions(
    game_state: Res<GameState>,
    mut players: Query<&mut Player>,
    keyboard: Res<ButtonInput<KeyCode>>,
) {
    if game_state.phase != GamePhase::Seeking {
        return;
    }

    // Handle seeker interactions
    if let Some(seeker_id) = game_state.seeker_id {
        for mut player in players.iter_mut() {
            if player.id == seeker_id && keyboard.just_pressed(KeyCode::KeyF) {
                player.is_interacting = true;
            }
        }
    }
}

fn check_win_conditions(
    mut game_state: ResMut<GameState>,
    players: Query<&Player>,
) {
    if game_state.phase != GamePhase::Seeking {
        return;
    }

    let hiders_count = players.iter()
        .filter(|p| Some(p.id) != game_state.seeker_id && !p.is_found)
        .count();

    if hiders_count == 0 {
        game_state.phase = GamePhase::GameOver;
    }
}

fn update_ui(
    game_state: Res<GameState>,
    network_state: Res<crate::networking::NetworkState>,
    server_state: Res<crate::networking::ServerState>,
    players: Query<&Player>,
    mut status_text: Query<&mut Text, With<GameStatus>>,
) {
    if let Ok(mut text) = status_text.single_mut() {
        let player_count = players.iter().count();
        let found_count = players.iter().filter(|p| p.is_found).count();
        
        let network_info = match network_state.connection_status {
            crate::networking::ConnectionStatus::Hosting => {
                format!("\n🌐 HOSTING on port {} - Others can join!", server_state.port)
            }
            crate::networking::ConnectionStatus::Connected => {
                format!("\n🌐 CONNECTED to {}", network_state.server_address)
            }
            crate::networking::ConnectionStatus::Connecting => {
                "\n🌐 Connecting...".to_string()
            }
            crate::networking::ConnectionStatus::Discovering => {
                "\n🌐 Discovering peers...".to_string()
            }
            crate::networking::ConnectionStatus::Failed(ref err) => {
                format!("\n🌐 Connection failed: {}", err)
            }
            crate::networking::ConnectionStatus::Disconnected => {
                "\n🌐 Press H to HOST game, J to JOIN game".to_string()
            }
        };
        
        let status = match game_state.phase {
            GamePhase::Lobby => {
                if player_count < MIN_PLAYERS {
                    format!("LOBBY - Players: {}/{} (Need {} to start)\nPress SPACE to start game\nWASD/Arrows: Move, H: Hide, F: Tag{}\nControls: H=Host, J=Join, D=Disconnect", 
                        player_count, MAX_PLAYERS, MIN_PLAYERS, network_info)
                } else if player_count > MAX_PLAYERS {
                    format!("LOBBY - Players: {}/{} (TOO MANY! Max {})\nWASD/Arrows: Move, H: Hide, F: Tag{}\nControls: H=Host, J=Join, D=Disconnect", 
                        player_count, MAX_PLAYERS, MAX_PLAYERS, network_info)
                } else {
                    format!("LOBBY - Players: {}/{} (Ready to start!)\nPress SPACE to start game\nWASD/Arrows: Move, H: Hide, F: Tag{}\nControls: H=Host, J=Join, D=Disconnect", 
                        player_count, MAX_PLAYERS, network_info)
                }
            }
            GamePhase::Hiding => {
                format!("HIDING PHASE - Time left: {:.1}s\nFind a house and press H to hide!{}", game_state.hiding_time_left, network_info)
            }
            GamePhase::Seeking => {
                let seeker_name = if let Some(seeker_id) = game_state.seeker_id {
                    players.iter()
                        .find(|p| p.id == seeker_id)
                        .map(|p| p.name.as_str())
                        .unwrap_or("Unknown")
                } else {
                    "None"
                };
                format!("SEEKING PHASE - Time left: {:.1}s\nSeeker: {}\nFound: {}/{}{}", 
                    game_state.game_time_left, seeker_name, found_count, player_count - 1, network_info)
            }
            GamePhase::GameOver => {
                let winner = if game_state.game_time_left <= 0.0 {
                    "Hiders win! Time ran out."
                } else {
                    "Seeker wins! Found everyone."
                };
                format!("GAME OVER - {}\nPress R to restart{}", winner, network_info)
            }
        };
        
        **text = status;
    }
}

fn animate_title(
    time: Res<Time>,
    mut title_query: Query<(&mut AnimatedTitle, &mut TextColor), With<GameTitle>>,
) {
    for (mut animated_title, mut text_color) in title_query.iter_mut() {
        animated_title.timer.tick(time.delta());
        
        // Create a pulsing effect
        let pulse = (time.elapsed_secs() * 2.0).sin() * 0.5 + 0.5;
        let r = 1.0;
        let g = 0.8 + pulse * 0.2;
        let b = 0.2 + pulse * 0.3;
        
        text_color.0 = Color::srgb(r, g, b);
        
        // Debug: Log when title is being animated
        if animated_title.timer.just_finished() {
            info!("Animating title with pulse: {}", pulse);
        }
    }
}

fn monitor_player_count(
    players: Query<Entity, With<Player>>,
    mut commands: Commands,
    ai_players: Query<Entity, (With<crate::networking::AIPlayer>, With<Player>)>,
) {
    let total_players = players.iter().count();
    
    // If we have too many players, remove excess AI players
    if total_players > MAX_PLAYERS {
        let excess = total_players - MAX_PLAYERS;
        let mut ai_entities: Vec<Entity> = ai_players.iter().collect();
        ai_entities.truncate(ai_entities.len().saturating_sub(excess));
        
        // Remove excess AI players
        for _ in 0..excess {
            if let Some(entity) = ai_entities.pop() {
                commands.entity(entity).despawn();
                info!("Removed AI player to maintain max player limit of {}", MAX_PLAYERS);
            }
        }
    }
}

fn ensure_minimum_players(
    mut commands: Commands,
    players: Query<&Player>,
    game_state: Res<GameState>,
) {
    // Only add AI players if we're in lobby and don't have enough players
    if game_state.phase != GamePhase::Lobby {
        return;
    }
    
    let current_count = players.iter().count();
    
    // Add AI players if we're below minimum (but don't exceed maximum)
    if current_count < MIN_PLAYERS {
        let players_to_add = (MIN_PLAYERS - current_count).min(MAX_PLAYERS - current_count);
        
        for i in 0..players_to_add {
            let position = Vec3::new(
                ((i + current_count) as f32 - 2.0) * 12.0,
                0.5,
                ((i + current_count) as f32 - 2.0) * 10.0,
            );
            let id = 2000 + current_count as u64 + i as u64;
            crate::networking::spawn_ai_player(&mut commands, id, position);
            info!("Added AI player {} to reach minimum player count", id);
        }
    }
}

fn follow_player_camera(
    mut camera_query: Query<&mut Transform, (With<Camera3d>, Without<LocalPlayer>)>,
    player_query: Query<&Transform, (With<LocalPlayer>, Without<Camera3d>)>,
) {
    if let (Ok(mut camera_transform), Ok(player_transform)) = 
        (camera_query.single_mut(), player_query.single()) {
        
        // Position camera behind and above the player
        let camera_offset = Vec3::new(0.0, 15.0, 20.0);
        let desired_position = player_transform.translation + camera_offset;
        
        // Smooth camera movement
        camera_transform.translation = camera_transform.translation.lerp(desired_position, 0.1);
        
        // Always look at the player
        camera_transform.look_at(player_transform.translation + Vec3::new(0.0, 1.0, 0.0), Vec3::Y);
    }
}

fn handle_network_controls(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut network_state: ResMut<crate::networking::NetworkState>,
    mut p2p_state: ResMut<crate::networking::P2PState>,
) {
    // H key: Start hosting
    if keyboard.just_pressed(KeyCode::KeyH) {
        match network_state.connection_status {
            crate::networking::ConnectionStatus::Disconnected | 
            crate::networking::ConnectionStatus::Discovering => {
                info!("Starting to host game...");
                network_state.connection_status = crate::networking::ConnectionStatus::Hosting;
                p2p_state.is_hosting = true;
                
                if let Err(e) = crate::networking::start_hosting() {
                    warn!("Failed to start hosting: {}", e);
                    network_state.connection_status = crate::networking::ConnectionStatus::Failed(e.to_string());
                }
            }
            _ => {
                warn!("Cannot start hosting - already connected or hosting");
            }
        }
    }
    
    // J key: Join first available game
    if keyboard.just_pressed(KeyCode::KeyJ) {
        match network_state.connection_status {
            crate::networking::ConnectionStatus::Disconnected | 
            crate::networking::ConnectionStatus::Discovering => {
                // Find any discovered peer to join
                let first_peer = network_state.discovered_peers.iter()
                    .next()
                    .map(|(peer_id, address)| (peer_id.clone(), address.clone()));
                
                if let Some((peer_id, address)) = first_peer {
                    info!("Attempting to join game at: {}", address);
                    network_state.connection_status = crate::networking::ConnectionStatus::Connecting;
                    
                    if let Err(e) = crate::networking::join_game(peer_id) {
                        warn!("Failed to join game: {}", e);
                        network_state.connection_status = crate::networking::ConnectionStatus::Failed(e.to_string());
                    }
                } else {
                    warn!("No hosting peers found to join");
                }
            }
            _ => {
                warn!("Cannot join game - already connected or hosting");
            }
        }
    }
    
    // D key: Disconnect
    if keyboard.just_pressed(KeyCode::KeyD) {
        match network_state.connection_status {
            crate::networking::ConnectionStatus::Connected |
            crate::networking::ConnectionStatus::Hosting |
            crate::networking::ConnectionStatus::Connecting => {
                info!("Disconnecting from network...");
                network_state.connection_status = crate::networking::ConnectionStatus::Disconnected;
                p2p_state.is_hosting = false;
                network_state.discovered_peers.clear();
                network_state.connected_players.clear();
                crate::networking::leave_game();
            }
            _ => {
                info!("Not connected to anything");
            }
        }
    }
}
