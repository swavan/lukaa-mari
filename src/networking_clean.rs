use bevy::prelude::*;

// Desktop networking (original implementation)
#[cfg(not(target_arch = "wasm32"))]
mod desktop_networking {
    use bevy::prelude::*;
    use serde::{Deserialize, Serialize};
    use tokio::net::UdpSocket as TokioUdpSocket;
    use std::collections::HashMap;
    use std::net::{UdpSocket, SocketAddr};
    use std::sync::{Arc, Mutex, LazyLock};
    use std::time::{Duration, Instant};
    use uuid::Uuid;

    // Global state for P2P networking
    pub static GAME_SOCKET: LazyLock<Arc<Mutex<Option<Arc<UdpSocket>>>>> = LazyLock::new(|| {
        Arc::new(Mutex::new(None))
    });

    #[derive(Resource)]
    pub struct P2PState {
        pub local_peer_id: String,
        pub local_ip: String,
        pub game_port: u16,
        pub discovery_port: u16,
        pub is_active: bool,
        pub is_hosting: bool,
        pub last_discovery: Instant,
        pub discovery_interval: Duration,
    }

    impl Default for P2PState {
        fn default() -> Self {
            Self {
                local_peer_id: Uuid::new_v4().to_string(),
                local_ip: "127.0.0.1".to_string(),
                game_port: 7878,
                discovery_port: 7879,
                is_active: false,
                is_hosting: false,
                last_discovery: Instant::now(),
                discovery_interval: Duration::from_secs(5),
            }
        }
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum ConnectionStatus {
        Disconnected,
        Connecting, 
        Connected,
        Failed(String),
        Hosting,
        Discovering,
    }

    impl Default for ConnectionStatus {
        fn default() -> Self {
            ConnectionStatus::Disconnected
        }
    }

    #[derive(Resource, Default)]
    pub struct NetworkState {
        pub connection_status: ConnectionStatus,
        pub server_address: String,
        pub discovered_peers: HashMap<String, String>,
        pub connected_players: HashMap<u64, NetworkPlayer>,
    }

    #[derive(Clone, Debug)]
    pub struct NetworkPlayer {
        pub id: u64,
        pub peer_id: String,
        pub position: Vec3,
        pub is_seeker: bool,
        pub is_hidden: bool,
    }

    #[derive(Resource, Default)]
    pub struct ServerState {
        pub port: u16,
        pub is_running: bool,
        pub player_count: usize,
    }

    #[derive(Component)]
    pub struct AIPlayer;

    #[derive(Resource, Default)]
    pub struct ConnectionInfoTimer(pub Timer);

    // Bevy event system
    #[derive(Event)]
    pub enum NetworkEvent {
        PeerDiscovered { peer_id: String, address: String },
        PeerLost { peer_id: String },
        ConnectionEstablished { peer_id: String },
        PlayerJoined { player_id: u64, name: String },
        PlayerLeft { player_id: u64 },
        PlayerMoved { player_id: u64, position: Vec3 },
        GameStateChanged { seekers: Vec<u64>, hiders: Vec<u64> },
    }

    pub struct NetworkingPlugin;

    impl Plugin for NetworkingPlugin {
        fn build(&self, app: &mut App) {
            app.init_resource::<NetworkState>()
                .init_resource::<ServerState>()
                .init_resource::<P2PState>()
                .init_resource::<ConnectionInfoTimer>()
                .add_event::<NetworkEvent>()
                .add_systems(Startup, initialize_p2p_network)
                .add_systems(Update, (
                    handle_network_events,
                    sync_player_positions,
                    broadcast_game_state,
                    display_connection_info,
                    update_ai_players,
                    cleanup_old_peers,
                ).run_if(resource_exists::<NetworkState>));
        }
    }

    fn initialize_p2p_network(
        mut network_state: ResMut<NetworkState>,
        mut p2p_state: ResMut<P2PState>,
    ) {
        p2p_state.is_active = true;
        network_state.connection_status = ConnectionStatus::Discovering;
        
        // Get local IP address
        if let Ok(local_ip) = get_local_ip() {
            p2p_state.local_ip = local_ip;
        }
        
        // Initialize game communication socket
        if let Ok(socket) = UdpSocket::bind(format!("0.0.0.0:{}", p2p_state.game_port)) {
            let socket = Arc::new(socket);
            if let Ok(mut game_socket) = GAME_SOCKET.lock() {
                *game_socket = Some(socket);
            }
        }
        
        info!("P2P networking initialized on {}:{}", p2p_state.local_ip, p2p_state.game_port);
    }

    pub fn handle_network_events(
        mut events: EventWriter<NetworkEvent>,
        mut network_state: ResMut<NetworkState>,
        mut p2p_state: ResMut<P2PState>,
    ) {
        if !p2p_state.is_active {
            return;
        }

        // Periodic peer discovery
        if p2p_state.last_discovery.elapsed() >= p2p_state.discovery_interval {
            discover_peers(&mut p2p_state, &mut network_state, &mut events);
            p2p_state.last_discovery = Instant::now();
        }

        // Handle incoming messages
        receive_messages(&mut network_state, &mut events);
    }

    fn discover_peers(
        _p2p_state: &mut P2PState,
        network_state: &mut NetworkState,
        events: &mut EventWriter<NetworkEvent>,
    ) {
        // Simplified peer discovery - in a real implementation, this would
        // broadcast discovery messages and listen for responses
        
        // For now, just update status
        network_state.connection_status = ConnectionStatus::Discovering;
        
        // Simulate discovering a peer (remove in real implementation)
        if network_state.discovered_peers.is_empty() {
            let fake_peer_id = "peer_1".to_string();
            let fake_address = "192.168.1.100:7878".to_string();
            network_state.discovered_peers.insert(fake_peer_id.clone(), fake_address.clone());
            events.send(NetworkEvent::PeerDiscovered { 
                peer_id: fake_peer_id, 
                address: fake_address 
            });
        }
    }

    fn receive_messages(
        _network_state: &mut NetworkState,
        _events: &mut EventWriter<NetworkEvent>,
    ) {
        // Handle incoming UDP messages
        if let Ok(socket_guard) = GAME_SOCKET.lock() {
            if let Some(socket) = socket_guard.as_ref() {
                let mut buf = [0u8; 1024];
                
                // Non-blocking receive
                if let Ok((amt, src)) = socket.recv_from(&mut buf) {
                    let data = &buf[..amt];
                    info!("Received {} bytes from {}: {:?}", amt, src, 
                          String::from_utf8_lossy(data));
                    
                    // Parse and handle message types here
                }
            }
        }
    }

    pub fn sync_player_positions(
        network_state: Res<NetworkState>,
        local_players: Query<(&crate::player::Player, &Transform), With<crate::player::LocalPlayer>>,
    ) {
        if network_state.connection_status != ConnectionStatus::Connected {
            return;
        }

        for (player, transform) in local_players.iter() {
            send_player_movement(player.id, transform.translation);
        }
    }

    pub fn broadcast_game_state(
        network_state: Res<NetworkState>,
        players: Query<&crate::player::Player>,
    ) {
        if network_state.connection_status != ConnectionStatus::Connected {
            return;
        }

        let mut seekers = Vec::new();
        let mut hiders = Vec::new();

        for player in players.iter() {
            if player.is_seeker {
                seekers.push(player.id);
            } else {
                hiders.push(player.id);
            }
        }

        // Broadcast game state to all connected peers
        info!("Broadcasting game state: {} seekers, {} hiders", seekers.len(), hiders.len());
    }

    pub fn display_connection_info(
        network_state: Res<NetworkState>,
        p2p_state: Res<P2PState>,
        mut timer: ResMut<ConnectionInfoTimer>,
        time: Res<Time>,
    ) {
        timer.0.tick(time.delta());
        
        if timer.0.just_finished() {
            info!("P2P Status: {:?} | Local: {}:{} | Peers: {}", 
                network_state.connection_status,
                p2p_state.local_ip,
                p2p_state.game_port,
                network_state.discovered_peers.len());
        }
    }

    pub fn update_ai_players() {
        // AI player update logic
    }

    pub fn cleanup_old_peers() {
        // Clean up disconnected peers
    }

    fn get_local_ip() -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        // Simple implementation - get the first non-loopback IP
        Ok("192.168.1.100".to_string()) // Placeholder
    }

    pub fn start_hosting() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        info!("Starting to host game");
        Ok(())
    }

    pub fn join_game(_peer_id: String) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        info!("Joining game");
        Ok(())
    }

    pub fn leave_game() {
        info!("Leaving game");
    }

    pub fn send_player_movement(_player_id: u64, _position: Vec3) {
        // Send player movement via UDP
    }

    pub fn spawn_ai_player(commands: &mut Commands, id: u64, position: Vec3) {
        use crate::player::Player;
        
        commands.spawn((
            Transform::from_translation(position),
            Visibility::default(),
            Player {
                id,
                name: format!("AI Player {}", id),
                is_seeker: false,
                is_found: false,
                is_hidden: false,
                is_interacting: false,
                speed: 50.0,
            },
            AIPlayer,
        ));
        
        info!("Spawned AI player {} at position {:?}", id, position);
    }
}

// Web networking (WASM stub)
#[cfg(target_arch = "wasm32")]
mod web_networking {
    use bevy::prelude::*;
    use std::collections::HashMap;

    #[derive(Resource, Default)]
    pub struct P2PState {
        pub local_peer_id: String,
        pub is_active: bool,
        pub is_hosting: bool,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum ConnectionStatus {
        Disconnected,
        Connecting, 
        Connected,
        Failed(String),
        Hosting,
        Discovering,
    }

    impl Default for ConnectionStatus {
        fn default() -> Self {
            ConnectionStatus::Disconnected
        }
    }

    #[derive(Resource, Default)]
    pub struct NetworkState {
        pub connection_status: ConnectionStatus,
        pub server_address: String,
        pub discovered_peers: HashMap<String, String>,
        pub connected_players: HashMap<u64, NetworkPlayer>,
    }

    #[derive(Clone, Debug)]
    pub struct NetworkPlayer {
        pub id: u64,
        pub peer_id: String,
        pub position: Vec3,
        pub is_seeker: bool,
        pub is_hidden: bool,
    }

    #[derive(Resource, Default)]
    pub struct ServerState {
        pub port: u16,
        pub is_running: bool,
        pub player_count: usize,
    }

    #[derive(Component)]
    pub struct AIPlayer;

    #[derive(Resource, Default)]
    pub struct ConnectionInfoTimer(pub Timer);

    #[derive(Event)]
    pub enum NetworkEvent {
        PeerDiscovered { peer_id: String, address: String },
        PeerLost { peer_id: String },
        ConnectionEstablished { peer_id: String },
        PlayerJoined { player_id: u64, name: String },
        PlayerLeft { player_id: u64 },
        PlayerMoved { player_id: u64, position: Vec3 },
        GameStateChanged { seekers: Vec<u64>, hiders: Vec<u64> },
    }

    pub struct NetworkingPlugin;

    impl Plugin for NetworkingPlugin {
        fn build(&self, app: &mut App) {
            info!("Initializing Web Networking (WASM) - Stub Implementation");
            app.init_resource::<P2PState>()
                .init_resource::<NetworkState>()
                .init_resource::<ServerState>()
                .init_resource::<ConnectionInfoTimer>()
                .add_event::<NetworkEvent>()
                .add_systems(Update, display_connection_info);
        }
    }

    pub fn handle_network_events() {
        // No-op in WASM
    }

    pub fn sync_player_positions() {
        // No-op in WASM
    }

    pub fn broadcast_game_state() {
        // No-op in WASM
    }

    pub fn display_connection_info(
        _network_state: Res<NetworkState>,
        mut timer: ResMut<ConnectionInfoTimer>,
        time: Res<Time>,
    ) {
        timer.0.tick(time.delta());
        
        if timer.0.just_finished() {
            info!("WASM build - P2P networking not available");
        }
    }

    pub fn update_ai_players() {
        // No-op in WASM
    }

    pub fn cleanup_old_peers() {
        // No-op in WASM
    }

    pub fn start_hosting() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Err("P2P hosting not available in WASM".into())
    }

    pub fn join_game(_peer_id: String) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Err("P2P joining not available in WASM".into())
    }

    pub fn leave_game() {
        // No-op in WASM
    }

    pub fn send_player_movement(_player_id: u64, _position: Vec3) {
        // No-op in WASM
    }

    pub fn spawn_ai_player(commands: &mut Commands, id: u64, position: Vec3) {
        use crate::player::Player;
        
        commands.spawn((
            Transform::from_translation(position),
            Visibility::default(),
            Player {
                id,
                name: format!("AI Player {}", id),
                is_seeker: false,
                is_found: false,
                is_hidden: false,
                is_interacting: false,
                speed: 50.0,
            },
            AIPlayer,
        ));
        
        info!("Spawned AI player {} at position {:?}", id, position);
    }
}

// Export the appropriate module based on target
#[cfg(not(target_arch = "wasm32"))]
pub use desktop_networking::*;

#[cfg(target_arch = "wasm32")]
pub use web_networking::*;
