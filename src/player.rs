use bevy::prelude::*;
use serde::{Deserialize, Serialize};

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, (spawn_local_player, setup_mobile_ui))
            .add_systems(Update, (
                player_movement,
                player_hiding,
                player_seeking,
                handle_mobile_controls,
                sync_player_to_network,
                handle_player_interactions_multiplayer,
            ));
    }
}

#[derive(Component, Clone, Serialize, Deserialize)]
pub struct Player {
    pub id: u64,
    pub name: String,
    pub is_seeker: bool,
    pub is_found: bool,
    pub is_hidden: bool,
    pub is_interacting: bool,
    pub speed: f32,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            id: rand::random(),
            name: "Player".to_string(),
            is_seeker: false,
            is_found: false,
            is_hidden: false,
            is_interacting: false,
            speed: 20.0, // Adjusted for 3D scale
        }
    }
}

#[derive(Component)]
pub struct LocalPlayer;

#[derive(Component)]
pub struct PlayerSprite;

fn spawn_local_player(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let player = Player::default();
    
    let player_mesh = meshes.add(Capsule3d::new(0.5, 1.5));
    let player_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.2, 0.7, 0.9),
        ..default()
    });
    
    commands.spawn((
        Mesh3d(player_mesh),
        MeshMaterial3d(player_material),
        Transform::from_translation(Vec3::new(0.0, 1.0, 0.0)),
        player,
        LocalPlayer,
        PlayerSprite,
    ));
}

fn player_movement(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mobile_input: Res<MobileInput>,
    mut players: Query<(&Player, &mut Transform), With<LocalPlayer>>,
) {
    for (player, mut transform) in players.iter_mut() {
        let mut direction = Vec3::ZERO;
        let mut has_input = false;

        // Keyboard input
        if keyboard.pressed(KeyCode::KeyW) || keyboard.pressed(KeyCode::ArrowUp) {
            direction.z -= 1.0;
            has_input = true;
        }
        if keyboard.pressed(KeyCode::KeyS) || keyboard.pressed(KeyCode::ArrowDown) {
            direction.z += 1.0;
            has_input = true;
        }
        if keyboard.pressed(KeyCode::KeyA) || keyboard.pressed(KeyCode::ArrowLeft) {
            direction.x -= 1.0;
            has_input = true;
        }
        if keyboard.pressed(KeyCode::KeyD) || keyboard.pressed(KeyCode::ArrowRight) {
            direction.x += 1.0;
            has_input = true;
        }

        // Mobile input (virtual joystick)
        if mobile_input.movement.length() > 0.1 {
            direction.x += mobile_input.movement.x;
            direction.z += mobile_input.movement.y; // Y axis of touch becomes Z axis in 3D
            has_input = true;
        }

        if has_input {
            // Normalize to prevent faster diagonal movement
            if direction.length() > 0.0 {
                direction = direction.normalize();
            }
            
            // Apply movement
            let old_position = transform.translation;
            transform.translation += direction * player.speed * time.delta_secs();
            
            // Debug: Print movement
            if old_position != transform.translation {
                info!("Player moved from {:?} to {:?}", old_position, transform.translation);
            }
            
            // Keep player on the ground (Y = 0.5 for the capsule height)
            transform.translation.y = 0.5;
            
            // Constrain to world bounds (approximate)
            let world_size = 100.0;
            transform.translation.x = transform.translation.x.clamp(-world_size, world_size);
            transform.translation.z = transform.translation.z.clamp(-world_size, world_size);
        }
    }
}

fn player_hiding(
    keyboard: Res<ButtonInput<KeyCode>>,
    mobile_input: Res<MobileInput>,
    mut players: Query<&mut Player, With<LocalPlayer>>,
    houses: Query<&Transform, (With<crate::world::House>, Without<Player>)>,
    player_transforms: Query<&Transform, (With<Player>, With<LocalPlayer>)>,
) {
    let hide_pressed = keyboard.just_pressed(KeyCode::KeyH) || mobile_input.hide_button;
    
    for mut player in players.iter_mut() {
        if hide_pressed && !player.is_seeker {
            // Check if player is near a house
            if let Ok(player_transform) = player_transforms.single() {
                for house_transform in houses.iter() {
                    let distance = player_transform.translation.distance(house_transform.translation);
                    if distance < 6.0 { // Within hiding distance (adjusted for 3D)
                        player.is_hidden = !player.is_hidden;
                        break;
                    }
                }
            }
        }
    }
}

fn player_seeking(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut seekers: Query<(&mut Player, &Transform), (With<LocalPlayer>, With<PlayerSprite>)>,
    mut hiders: Query<(&mut Player, &Transform), (Without<LocalPlayer>, With<PlayerSprite>)>,
    mobile_input: Res<MobileInput>,
) {
    let tag_pressed = keyboard.just_pressed(KeyCode::KeyF) || mobile_input.tag_button;
    
    for (seeker, seeker_transform) in seekers.iter_mut() {
        if seeker.is_seeker && tag_pressed {
            // Check if seeker is near any hider
            for (mut hider, hider_transform) in hiders.iter_mut() {
                if !hider.is_found && !hider.is_hidden {
                    let distance = seeker_transform.translation.distance(hider_transform.translation);
                    if distance < 5.0 { // Within tagging distance (adjusted for 3D)
                        hider.is_found = true;
                    }
                }
            }
        }
    }
}

// Mobile input resource
#[derive(Resource, Default)]
pub struct MobileInput {
    pub movement: Vec2,
    pub hide_button: bool,
    pub tag_button: bool,
    pub start_button: bool,
}

// Mobile UI components
#[derive(Component)]
struct MobileControlButton {
    action: MobileAction,
}

#[derive(Clone)]
enum MobileAction {
    Hide,
    Tag,
    Start,
}

fn setup_mobile_ui(mut commands: Commands) {
    commands.init_resource::<MobileInput>();
    
    // Show mobile controls on touch devices (Android and iOS)
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        // Virtual joystick area (bottom left)
        commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(50.0),
                left: Val::Px(50.0),
                width: Val::Px(120.0),
                height: Val::Px(120.0),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.3)),
            BorderColor(Color::WHITE),
            VirtualJoystick,
        ));

        // Hide button (bottom center)
        commands.spawn((
            Button,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(50.0),
                left: Val::Px(50.0),
                margin: UiRect::left(Val::Px(200.0)),
                width: Val::Px(80.0),
                height: Val::Px(80.0),
                ..default()
            },
            BackgroundColor(Color::srgb(0.2, 0.8, 0.2)),
            MobileControlButton { action: MobileAction::Hide },
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("HIDE"),
                TextFont { font_size: 16.0, ..default() },
                TextColor(Color::WHITE),
            ));
        });

        // Tag button (bottom right)
        commands.spawn((
            Button,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(50.0),
                right: Val::Px(50.0),
                width: Val::Px(80.0),
                height: Val::Px(80.0),
                ..default()
            },
            BackgroundColor(Color::srgb(0.8, 0.2, 0.2)),
            MobileControlButton { action: MobileAction::Tag },
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("TAG"),
                TextFont { font_size: 16.0, ..default() },
                TextColor(Color::WHITE),
            ));
        });

        // Start button (center)
        commands.spawn((
            Button,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(50.0),
                right: Val::Px(50.0),
                width: Val::Px(100.0),
                height: Val::Px(50.0),
                ..default()
            },
            BackgroundColor(Color::srgb(0.2, 0.2, 0.8)),
            MobileControlButton { action: MobileAction::Start },
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("START"),
                TextFont { font_size: 16.0, ..default() },
                TextColor(Color::WHITE),
            ));
        });
    }
}

#[derive(Component)]
struct VirtualJoystick;

fn handle_mobile_controls(
    mut mobile_input: ResMut<MobileInput>,
    touches: Res<Touches>,
    mut button_query: Query<(&Interaction, &MobileControlButton), (Changed<Interaction>, With<Button>)>,
    joystick_query: Query<(&Node, &GlobalTransform), With<VirtualJoystick>>,
    windows: Query<&Window>,
) {
    // Reset mobile input
    mobile_input.movement = Vec2::ZERO;
    mobile_input.hide_button = false;
    mobile_input.tag_button = false;
    mobile_input.start_button = false;

    // Handle button presses
    for (interaction, control_button) in button_query.iter_mut() {
        if *interaction == Interaction::Pressed {
            match control_button.action {
                MobileAction::Hide => mobile_input.hide_button = true,
                MobileAction::Tag => mobile_input.tag_button = true,
                MobileAction::Start => mobile_input.start_button = true,
            }
        }
    }

    // Handle virtual joystick
    if let Ok((_joystick_node, joystick_transform)) = joystick_query.single() {
        if let Ok(_window) = windows.single() {
            for touch in touches.iter() {
                let touch_pos = touch.position();
                let joystick_pos = joystick_transform.translation().truncate();
                let joystick_size = Vec2::new(120.0, 120.0); // joystick size

                // Check if touch is within joystick area
                let joystick_rect = bevy::math::Rect::from_center_size(joystick_pos, joystick_size);
                
                if joystick_rect.contains(touch_pos) {
                    let center = joystick_pos;
                    let offset = touch_pos - center;
                    let distance = offset.length();
                    let max_distance = 50.0; // Maximum joystick range
                    
                    if distance > 0.0 {
                        mobile_input.movement = (offset / distance) * (distance / max_distance).min(1.0);
                    }
                }
            }
        }
    }
}

// New multiplayer systems

fn sync_player_to_network(
    time: Res<Time>,
    local_players: Query<(&Player, &Transform), (With<LocalPlayer>, Changed<Transform>)>,
    network_state: Res<crate::networking::NetworkState>,
) {
    if network_state.connection_status != crate::networking::ConnectionStatus::Connected {
        return;
    }
    
    for (player, transform) in local_players.iter() {
        // Send player update to network
        let message = crate::networking::NetworkMessage::PlayerUpdate {
            player_id: player.id,
            position: transform.translation.to_array(),
            rotation: transform.rotation.to_array(),
            is_seeker: player.is_seeker,
            is_hidden: player.is_hidden,
            is_found: player.is_found,
        };
        
        crate::networking::broadcast_message(&message);
    }
}

fn handle_player_interactions_multiplayer(
    mut local_players: Query<&mut Player, With<LocalPlayer>>,
    remote_players: Res<crate::game::MultiplayerState>,
    keyboard: Res<ButtonInput<KeyCode>>,
    game_state: Res<crate::game::GameState>,
) {
    if game_state.phase != crate::game::GamePhase::Seeking {
        return;
    }
    
    if keyboard.just_pressed(KeyCode::KeyE) {
        for mut local_player in local_players.iter_mut() {
            if local_player.is_seeker {
                // Check for nearby players to "find"
                let local_pos = Vec3::ZERO; // In a real game, you'd get this from transform
                
                for (remote_id, remote_player) in &remote_players.remote_players {
                    let distance = local_pos.distance(remote_player.position);
                    
                    if distance < 3.0 && !remote_player.is_found {
                        // Found a player!
                        crate::networking::notify_player_found(local_player.id, *remote_id);
                        info!("🎯 Found player {}!", remote_id);
                        break;
                    }
                }
            } else {
                // Toggle hiding state
                local_player.is_hidden = !local_player.is_hidden;
                crate::networking::notify_player_hiding(local_player.id, local_player.is_hidden);
                info!("Player is now {}", if local_player.is_hidden { "hidden" } else { "visible" });
            }
        }
    }
}

// Helper function to get player position (for interaction checks)
pub fn get_local_player_position(
    local_players: Query<&Transform, With<LocalPlayer>>,
) -> Option<Vec3> {
    local_players.iter().next().map(|t| t.translation)
}

// Network event handlers for player updates
pub fn handle_remote_player_update(
    player_id: u64,
    position: Vec3,
    rotation: Quat,
    is_seeker: bool,
    is_hidden: bool,
    is_found: bool,
    mut remote_players: ResMut<crate::game::MultiplayerState>,
) {
    if let Some(remote_player) = remote_players.remote_players.get_mut(&player_id) {
        remote_player.position = position;
        remote_player.rotation = rotation;
        remote_player.is_seeker = is_seeker;
        remote_player.is_hidden = is_hidden;
        remote_player.is_found = is_found;
    }
}
