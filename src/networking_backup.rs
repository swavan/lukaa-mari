// Networking module for peer-to-peer multiplayer functionality
// Desktop and mobile use basic P2P infrastructure, WASM uses stubs

#[cfg(not(target_arch = "wasm32"))]
mod desktop_networking {
    use bevy::prelude::*;
    use serde::{Deserialize, Serialize};
    use std::collections::HashMap;
    use std::error::Error;
    use std::net::{UdpSocket, SocketAddr};
    use std::sync::{Arc, Mutex, LazyLock};
    use std::thread;

    // Shared state between main thread and networking threads
    static NETWORK_EVENTS: LazyLock<Mutex<Vec<NetworkEvent>>> = LazyLock::new(|| Mutex::new(Vec::new()));
    static DISCOVERED_PEERS: LazyLock<Mutex<HashMap<String, PeerInfo>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
    static GAME_SOCKET: LazyLock<Mutex<Option<Arc<UdpSocket>>>> = LazyLock::new(|| Mutex::new(None));

    // Simple P2P state without complex libp2p integration for now
    #[derive(Resource)]
    pub struct P2PState {
        pub local_peer_id: String,
        pub is_active: bool,
        pub is_hosting: bool,
        pub discovery_port: u16,
        pub game_port: u16,
        pub local_ip: String,
    }

    impl Default for P2PState {
        fn default() -> Self {
            Self {
                local_peer_id: uuid::Uuid::new_v4().to_string(),
                is_active: false,
                is_hosting: false,
                discovery_port: 7777,
                game_port: 7778,
                local_ip: "0.0.0.0".to_string(),
            }
        }
    }

    #[derive(Resource)]
    pub struct ConnectionInfoTimer(pub Timer);

    impl Default for ConnectionInfoTimer {
        fn default() -> Self {
            Self(Timer::from_seconds(5.0, TimerMode::Repeating))
        }
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum ConnectionStatus {
        Disconnected,
        Discovering,
        Connected,
        Failed(String),
        Hosting,
        Connecting,  // Add this for compatibility with game.rs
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
        pub discovered_peers: HashMap<String, PeerInfo>,
        pub connected_players: HashMap<u64, NetworkPlayer>,
    }

    #[derive(Clone, Debug)]
    pub struct PeerInfo {
        pub peer_id: String,
        pub address: String,
        pub game_port: u16,
        pub player_name: String,
        pub is_hosting: bool,
        pub last_seen: std::time::Instant,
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
        pub is_active: bool,
        pub port: u16,
    }

    #[derive(Component)]
    pub struct AIPlayer;

    #[derive(Serialize, Deserialize, Debug, Clone)]
    pub enum DiscoveryMessage {
        Announce {
            peer_id: String,
            game_port: u16,
            player_name: String,
            is_hosting: bool,
        },
        Response {
            peer_id: String,
            game_port: u16,
            player_name: String,
        },
        Join {
            peer_id: String,
            player_name: String,
        },
    }

    #[derive(Serialize, Deserialize, Debug, Clone)]
    pub enum GameMessage {
        Join {
            player_id: u64,
            name: String,
        },
        Leave {
            player_id: u64,
        },
        Move {
            player_id: u64,
            position: Vec3,
        },
        Hide {
            player_id: u64,
            house_position: Vec3,
        },
        Seek {
            player_id: u64,
        },
        GameState {
            seekers: Vec<u64>,
            hiders: Vec<u64>,
        },
        StartGame,
    }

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
            info!("Initializing Web Networking (WASM) - Stub Implementation");
            app.init_resource::<P2PState>()
                .init_resource::<NetworkState>()
                .init_resource::<ServerState>()
                .add_event::<NetworkEvent>();
        }
    }
}

#[derive(Component)]
pub struct AIPlayer;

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
            info!("Game communication socket bound to port {}", p2p_state.game_port);
        } else {
            warn!("Failed to bind game communication socket to port {}", p2p_state.game_port);
        }
        
        info!("P2P network initialized with peer ID: {}", p2p_state.local_peer_id);
        info!("Local IP: {}, Discovery port: {}", p2p_state.local_ip, p2p_state.discovery_port);
        info!("Starting peer discovery...");
        
        // Start UDP discovery listener in background
        start_discovery_listener(p2p_state.local_peer_id.clone(), p2p_state.discovery_port);
        
        // Start game message listener
        start_game_message_listener(p2p_state.game_port + 2);
        
        // Start periodic peer announcements
        start_peer_announcements(p2p_state.local_peer_id.clone(), p2p_state.discovery_port);
    }

    fn get_local_ip() -> Result<String, Box<dyn Error + Send + Sync>> {
        // Try to connect to a public DNS to determine local IP
        let socket = UdpSocket::bind("0.0.0.0:0")?;
        socket.connect("8.8.8.8:80")?;
        let local_addr = socket.local_addr()?;
        Ok(local_addr.ip().to_string())
    }

    fn start_discovery_listener(peer_id: String, port: u16) {
        let socket_addr = format!("0.0.0.0:{}", port);
        
        thread::spawn(move || {
            if let Ok(socket) = UdpSocket::bind(&socket_addr) {
                info!("Discovery listener started on {}", socket_addr);
                
                let mut buf = [0; 1024];
                loop {
                    match socket.recv_from(&mut buf) {
                        Ok((size, src)) => {
                            let data = &buf[..size];
                            if let Ok(msg_str) = std::str::from_utf8(data) {
                                if let Ok(discovery_msg) = serde_json::from_str::<DiscoveryMessage>(msg_str) {
                                    handle_discovery_message(discovery_msg, src, &peer_id, &socket);
                                }
                            }
                        }
                        Err(e) => {
                            warn!("Error receiving discovery message: {}", e);
                        }
                    }
                }
            } else {
                error!("Failed to bind discovery listener to {}", socket_addr);
            }
        });
    }

    fn start_peer_announcements(peer_id: String, port: u16) {
        thread::spawn(move || {
            if let Ok(socket) = UdpSocket::bind("0.0.0.0:0") {
                socket.set_broadcast(true).ok();
                
                let announce_msg = DiscoveryMessage::Announce {
                    peer_id: peer_id.clone(),
                    game_port: port + 1,
                    player_name: "Player".to_string(),
                    is_hosting: true,
                };
                
                loop {
                    // Broadcast announcement every 5 seconds
                    if let Ok(msg_json) = serde_json::to_string(&announce_msg) {
                        let broadcast_addr = format!("255.255.255.255:{}", port);
                        if let Err(e) = socket.send_to(msg_json.as_bytes(), &broadcast_addr) {
                            warn!("Failed to send broadcast: {}", e);
                        } else {
                            debug!("Sent peer announcement broadcast");
                        }
                    }
                    
                    std::thread::sleep(std::time::Duration::from_secs(5));
                }
            }
        });
    }

    fn start_game_message_listener(port: u16) {
        thread::spawn(move || {
            let socket_addr = format!("0.0.0.0:{}", port);
            
            if let Ok(socket) = UdpSocket::bind(&socket_addr) {
                info!("Game message listener started on {}", socket_addr);
                
                let mut buf = [0; 2048];
                loop {
                    match socket.recv_from(&mut buf) {
                        Ok((size, src)) => {
                            let data = &buf[..size];
                            if let Ok(msg_str) = std::str::from_utf8(data) {
                                if let Ok(game_msg) = serde_json::from_str::<GameMessage>(msg_str) {
                                    handle_game_message(game_msg, src);
                                }
                            }
                        }
                        Err(e) => {
                            warn!("Error receiving game message: {}", e);
                        }
                    }
                }
            } else {
                error!("Failed to bind game message listener to {}", socket_addr);
            }
        });
    }

    fn handle_game_message(msg: GameMessage, _src: SocketAddr) {
        // Process incoming game messages and generate appropriate network events
        if let Ok(mut events) = NETWORK_EVENTS.lock() {
            match msg {
                GameMessage::Join { player_id, name } => {
                    info!("Player {} ({}) joined the game", player_id, name);
                    events.push(NetworkEvent::PlayerJoined { player_id, name });
                }
                GameMessage::Leave { player_id } => {
                    info!("Player {} left the game", player_id);
                    events.push(NetworkEvent::PlayerLeft { player_id });
                }
                GameMessage::Move { player_id, position } => {
                    debug!("Player {} moved to {:?}", player_id, position);
                    events.push(NetworkEvent::PlayerMoved { player_id, position });
                }
                GameMessage::Hide { player_id, house_position } => {
                    info!("Player {} is hiding at {:?}", player_id, house_position);
                    // Could generate a specific hiding event
                }
                GameMessage::Seek { player_id } => {
                    info!("Player {} started seeking", player_id);
                    // Could generate a specific seeking event
                }
                GameMessage::GameState { seekers, hiders } => {
                    info!("Game state update: {} seekers, {} hiders", seekers.len(), hiders.len());
                    events.push(NetworkEvent::GameStateChanged { seekers, hiders });
                }
                GameMessage::StartGame => {
                    info!("Game started!");
                    // Could generate a game start event
                }
            }
        }
    }

    fn handle_discovery_message(
        msg: DiscoveryMessage,
        src: SocketAddr,
        local_peer_id: &str,
        socket: &UdpSocket,
    ) {
        match msg {
            DiscoveryMessage::Announce { peer_id, game_port, player_name, is_hosting } => {
                if peer_id != local_peer_id {
                    info!("Discovered peer: {} ({}) from {} - hosting: {}", 
                        peer_id, player_name, src.ip(), is_hosting);
                    
                    // Store discovered peer
                    if let Ok(mut peers) = DISCOVERED_PEERS.lock() {
                        peers.insert(peer_id.clone(), PeerInfo {
                            peer_id: peer_id.clone(),
                            address: src.ip().to_string(),
                            game_port,
                            player_name: player_name.clone(),
                            is_hosting,
                            last_seen: std::time::Instant::now(),
                        });
                    }
                    
                    // Send network event
                    if let Ok(mut events) = NETWORK_EVENTS.lock() {
                        events.push(NetworkEvent::PeerDiscovered {
                            peer_id: peer_id.clone(),
                            address: src.ip().to_string(),
                        });
                    }
                    
                    // Send response
                    let response = DiscoveryMessage::Response {
                        peer_id: local_peer_id.to_string(),
                        game_port: game_port,
                        player_name: "LocalPlayer".to_string(),
                    };
                    
                    if let Ok(response_json) = serde_json::to_string(&response) {
                        if let Err(e) = socket.send_to(response_json.as_bytes(), src) {
                            warn!("Failed to send discovery response: {}", e);
                        }
                    }
                }
            }
            DiscoveryMessage::Response { peer_id, player_name, game_port } => {
                if peer_id != local_peer_id {
                    info!("Received response from peer: {} ({}) at {}", peer_id, player_name, src.ip());
                    
                    // Store peer info
                    if let Ok(mut peers) = DISCOVERED_PEERS.lock() {
                        peers.insert(peer_id.clone(), PeerInfo {
                            peer_id: peer_id.clone(),
                            address: src.ip().to_string(),
                            game_port,
                            player_name: player_name.clone(),
                            is_hosting: false,
                            last_seen: std::time::Instant::now(),
                        });
                    }
                }
            }
            DiscoveryMessage::Join { peer_id, player_name } => {
                if peer_id != local_peer_id {
                    info!("Peer {} ({}) wants to join the game", peer_id, player_name);
                    
                    // Send network event for join request
                    if let Ok(mut events) = NETWORK_EVENTS.lock() {
                        events.push(NetworkEvent::ConnectionEstablished {
                            peer_id: peer_id.clone(),
                        });
                    }
                }
            }
        }
    }

    pub fn handle_network_events(
        mut network_events: EventWriter<NetworkEvent>,
        mut network_state: ResMut<NetworkState>,
    ) {
        // Process events from background networking threads
        if let Ok(mut events) = NETWORK_EVENTS.lock() {
            for event in events.drain(..) {
                match &event {
                    NetworkEvent::PeerDiscovered { peer_id, address } => {
                        info!("Processing peer discovery: {} at {}", peer_id, address);
                    }
                    NetworkEvent::ConnectionEstablished { peer_id } => {
                        info!("Connection established with peer: {}", peer_id);
                        network_state.connection_status = ConnectionStatus::Connected;
                    }
                    NetworkEvent::PlayerJoined { player_id, name } => {
                        info!("Network player {} ({}) joined the game", player_id, name);
                        // Add the network player to our state
                        let network_player = NetworkPlayer {
                            id: *player_id,
                            peer_id: format!("peer_{}", player_id),
                            position: Vec3::ZERO,
                            is_seeker: false,
                            is_hidden: false,
                        };
                        network_state.connected_players.insert(*player_id, network_player);
                    }
                    NetworkEvent::PlayerLeft { player_id } => {
                        info!("Network player {} left the game", player_id);
                        network_state.connected_players.remove(player_id);
                    }
                    NetworkEvent::PlayerMoved { player_id, position } => {
                        // Update position of network player
                        if let Some(player) = network_state.connected_players.get_mut(player_id) {
                            player.position = *position;
                            debug!("Updated network player {} position to {:?}", player_id, position);
                        }
                    }
                    NetworkEvent::GameStateChanged { seekers, hiders } => {
                        info!("Game state changed: {} seekers, {} hiders", seekers.len(), hiders.len());
                        // Update game state for network players
                        for (player_id, player) in network_state.connected_players.iter_mut() {
                            player.is_seeker = seekers.contains(player_id);
                            player.is_hidden = hiders.contains(player_id);
                        }
                    }
                    _ => {}
                }
                network_events.write(event);
            }
        }

        // Update discovered peers from background thread
        if let Ok(discovered) = DISCOVERED_PEERS.lock() {
            for (peer_id, peer_info) in discovered.iter() {
                network_state.discovered_peers.insert(peer_id.clone(), peer_info.clone());
            }
        }
    }

    pub fn sync_player_positions(
        network_state: Res<NetworkState>,
        local_players: Query<(&crate::player::Player, &Transform), With<crate::player::LocalPlayer>>,
    ) {
        if network_state.connection_status != ConnectionStatus::Connected &&
           network_state.connection_status != ConnectionStatus::Hosting {
            return;
        }

        // Send local player position to peers
        for (player, transform) in local_players.iter() {
            send_player_movement(player.id, transform.translation);
        }
    }

    pub fn broadcast_game_state(
        network_state: Res<NetworkState>,
        players: Query<&crate::player::Player>,
    ) {
        if network_state.connection_status != ConnectionStatus::Connected &&
           network_state.connection_status != ConnectionStatus::Hosting {
            return;
        }

        let mut seekers = Vec::new();
        let mut hiders = Vec::new();

        for player in players.iter() {
            if player.is_seeker {
                seekers.push(player.id);
            } else if player.is_hidden {
                hiders.push(player.id);
            }
        }

        let message = GameMessage::GameState { seekers, hiders };
        broadcast_game_message(message, &network_state);
    }

    pub fn broadcast_game_message(message: GameMessage, network_state: &NetworkState) {
        // Serialize and send message to all connected peers
        if let Ok(msg_json) = serde_json::to_string(&message) {
            if let Ok(game_socket) = GAME_SOCKET.lock() {
                if let Some(ref socket) = *game_socket {
                    // Send to all discovered peers that we're connected to
                    for (peer_id, peer_info) in &network_state.discovered_peers {
                        let target_addr = format!("{}:{}", peer_info.address, peer_info.game_port);
                        if let Ok(addr) = target_addr.parse::<SocketAddr>() {
                            if let Err(e) = socket.send_to(msg_json.as_bytes(), addr) {
                                warn!("Failed to send message to peer {}: {}", peer_id, e);
                            } else {
                                debug!("Sent message to peer {} at {}: {:?}", peer_id, addr, message);
                            }
                        }
                    }
                }
            }
        } else {
            error!("Failed to serialize game message: {:?}", message);
        }
    }

    pub fn update_ai_players(
        mut ai_players: Query<(&mut Transform, &mut crate::player::Player), With<AIPlayer>>,
        time: Res<Time>,
        network_state: Res<NetworkState>,
    ) {
        for (mut transform, mut player) in ai_players.iter_mut() {
            // Simple AI behavior: move randomly
            let speed = player.speed;
            let dt = time.delta_secs();
            
            // Random movement pattern
            let time_factor = time.elapsed_secs();
            let x_offset = (time_factor * 0.5 + player.id as f32).sin() * speed * dt;
            let z_offset = (time_factor * 0.3 + player.id as f32).cos() * speed * dt;
            
            transform.translation.x += x_offset;
            transform.translation.z += z_offset;
            
            // Keep AI players within bounds
            transform.translation.x = transform.translation.x.clamp(-100.0, 100.0);
            transform.translation.z = transform.translation.z.clamp(-100.0, 100.0);
            
            // Send position updates if connected
            if network_state.connection_status == ConnectionStatus::Connected ||
               network_state.connection_status == ConnectionStatus::Hosting {
                send_player_movement(player.id, transform.translation);
            }
            
            // Simple AI decision making
            if !player.is_seeker && !player.is_hidden {
                // AI should try to hide occasionally
                if time_factor as u64 % 10 == player.id % 10 {
                    player.is_hidden = true;
                    info!("AI Player {} decided to hide", player.id);
                }
            }
        }
    }

    pub fn display_connection_info(
        network_state: Res<NetworkState>,
        mut timer: ResMut<ConnectionInfoTimer>,
        time: Res<Time>,
    ) {
        timer.0.tick(time.delta());
        
        if timer.0.just_finished() {
            match network_state.connection_status {
                ConnectionStatus::Discovering => {
                    info!("P2P Status: Discovering peers... ({} found)", network_state.discovered_peers.len());
                }
                ConnectionStatus::Connected => {
                    info!("P2P Status: Connected to {} peers, {} players in game", 
                        network_state.discovered_peers.len(),
                        network_state.connected_players.len()
                    );
                }
                ConnectionStatus::Disconnected => {
                    info!("P2P Status: Disconnected - searching for peers");
                }
                ConnectionStatus::Failed(ref error) => {
                    warn!("P2P Status: Connection failed - {}", error);
                }
                _ => {}
            }
        }
    }

    pub fn cleanup_old_peers(mut network_state: ResMut<NetworkState>) {
        // Clean up peers that haven't been seen for more than 30 seconds
        let now = std::time::Instant::now();
        let timeout = std::time::Duration::from_secs(30);
        
        if let Ok(mut discovered) = DISCOVERED_PEERS.lock() {
            let mut to_remove = Vec::new();
            
            for (peer_id, peer_info) in discovered.iter() {
                if now.duration_since(peer_info.last_seen) > timeout {
                    to_remove.push(peer_id.clone());
                }
            }
            
            for peer_id in to_remove {
                info!("Removing inactive peer: {}", peer_id);
                discovered.remove(&peer_id);
                network_state.discovered_peers.remove(&peer_id);
                
                // Send peer lost event
                if let Ok(mut events) = NETWORK_EVENTS.lock() {
                    events.push(NetworkEvent::PeerLost { peer_id });
                }
            }
        }
    }

    // Public API functions for game integration
    pub fn start_hosting() -> Result<(), Box<dyn Error + Send + Sync>> {
        info!("Starting to host a game session");
        // Host automatically starts discovering and accepting connections
        // The discovery system is already running, just need to mark as hosting
        Ok(())
    }

    pub fn join_game(peer_id: String) -> Result<(), Box<dyn Error + Send + Sync>> {
        info!("Attempting to join game hosted by peer: {}", peer_id);
        
        // Send join message to the specific peer
        if let Ok(peers) = DISCOVERED_PEERS.lock() {
            if let Some(peer_info) = peers.get(&peer_id) {
                let socket = UdpSocket::bind("0.0.0.0:0")?;
                let join_msg = DiscoveryMessage::Join {
                    peer_id: peer_id.clone(),
                    player_name: "JoiningPlayer".to_string(),
                };
                
                let msg_json = serde_json::to_string(&join_msg)?;
                let target_addr = format!("{}:{}", peer_info.address, peer_info.game_port);
                
                socket.send_to(msg_json.as_bytes(), &target_addr)?;
                info!("Sent join request to {} at {}", peer_info.player_name, target_addr);
                
                // Also send a game join message
                let game_join_msg = GameMessage::Join {
                    player_id: 1, // This should be the local player's ID
                    name: "LocalPlayer".to_string(),
                };
                
                let game_msg_json = serde_json::to_string(&game_join_msg)?;
                socket.send_to(game_msg_json.as_bytes(), &target_addr)?;
                
                // Add connection established event
                if let Ok(mut events) = NETWORK_EVENTS.lock() {
                    events.push(NetworkEvent::ConnectionEstablished {
                        peer_id: peer_id.clone(),
                    });
                }
            }
        }
        
        Ok(())
    }

    pub fn leave_game() {
        info!("Leaving the current game session");
        
        // Send leave message to all discovered peers
        if let Ok(game_socket) = GAME_SOCKET.lock() {
            if let Some(ref socket) = *game_socket {
                let leave_msg = GameMessage::Leave {
                    player_id: 1, // This should be the local player's ID
                };
                
                if let Ok(msg_json) = serde_json::to_string(&leave_msg) {
                    if let Ok(discovered) = DISCOVERED_PEERS.lock() {
                        for (peer_id, peer_info) in discovered.iter() {
                            let target_addr = format!("{}:{}", peer_info.address, peer_info.game_port);
                            if let Ok(addr) = target_addr.parse::<SocketAddr>() {
                                if let Err(e) = socket.send_to(msg_json.as_bytes(), addr) {
                                    warn!("Failed to send leave message to peer {}: {}", peer_id, e);
                                } else {
                                    info!("Sent leave message to peer {}", peer_id);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn send_player_movement(player_id: u64, position: Vec3) {
        let message = GameMessage::Move { player_id, position };
        
        // Send via game socket to all discovered peers
        if let Ok(msg_json) = serde_json::to_string(&message) {
            if let Ok(game_socket) = GAME_SOCKET.lock() {
                if let Some(ref socket) = *game_socket {
                    if let Ok(discovered) = DISCOVERED_PEERS.lock() {
                        for (_peer_id, peer_info) in discovered.iter() {
                            let target_addr = format!("{}:{}", peer_info.address, peer_info.game_port);
                            if let Ok(addr) = target_addr.parse::<SocketAddr>() {
                                if let Err(e) = socket.send_to(msg_json.as_bytes(), addr) {
                                    debug!("Failed to send movement to {}: {}", addr, e);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn spawn_ai_player(commands: &mut Commands, id: u64, position: Vec3) {
        use crate::player::Player;
        
        // Create a simple AI player entity with all required components
        commands.spawn((
            // Basic transform and spatial bundle
            Transform::from_translation(position),
            Visibility::default(),
            // Player component
            Player {
                id,
                name: format!("AI Player {}", id),
                is_seeker: false,
                is_found: false,
                is_hidden: false,
                is_interacting: false,
                speed: 50.0,
            },
            // AI marker
            AIPlayer,
        ));
        
        info!("Spawned AI player {} at position {:?}", id, position);
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub use desktop_networking::*;

// Web networking using libp2p for WASM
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
                .add_event::<NetworkEvent>();
        }
    }
}
        pub is_active: bool,
        pub port: u16,
    }

    #[derive(Component)]
    pub struct AIPlayer;

    #[derive(Resource, Default)]
    pub struct ConnectionInfoTimer(pub Timer);

    #[derive(Event)]
    pub enum NetworkEvent {
        PeerConnected { peer_id: String },
        PeerDisconnected { peer_id: String },
        GameMessage { from: String, message: GameMessage },
        PeerLost { peer_id: String },
    }

    #[derive(Serialize, Deserialize, Clone, Debug)]
    pub enum GameMessage {
        PlayerMovement { 
            player_id: u64,
            position: [f32; 3],
            velocity: [f32; 3],
        },
        PlayerAction {
            player_id: u64,
            action: String,
        },
        GameState {
            phase: String,
            seeker_id: Option<u64>,
            time_remaining: f32,
        },
        JoinRequest {
            player_name: String,
        },
        JoinResponse {
            accepted: bool,
            player_id: Option<u64>,
        },
    }

    pub struct NetworkingPlugin;

    impl Plugin for NetworkingPlugin {
        fn build(&self, app: &mut App) {
            app.add_plugins(TaskPoolPlugin::default())
                .init_resource::<P2PState>()
                .init_resource::<NetworkState>()
                .init_resource::<ServerState>()
                .init_resource::<ConnectionInfoTimer>()
                .add_event::<NetworkEvent>()
                .add_systems(Startup, initialize_web_p2p)
                .add_systems(Update, (
                    handle_network_events,
                    sync_player_positions,
                    display_connection_info,
                ).run_if(resource_exists::<P2PState>()));
        }
    }

    async fn create_web_swarm() -> Result<Swarm<WebBehaviour>, Box<dyn std::error::Error>> {
        let local_key = libp2p::identity::Keypair::generate_ed25519();
        let local_peer_id = PeerId::from(local_key.public());
        
        info!("Local peer id: {local_peer_id}");

        let transport = websocket::WsConfig::new(
            libp2p::core::transport::dummy::DummyTransport::new()
        )
        .upgrade(libp2p::core::upgrade::Version::V1)
        .authenticate(noise::Config::new(&local_key)?)
        .multiplex(yamux::Config::default());

        let behaviour = WebBehaviour {
            identify: identify::Behaviour::new(identify::Config::new(
                "/ipfs/0.1.0".into(),
                local_key.public(),
            )),
            kademlia: kad::Behaviour::new(
                local_peer_id,
                kad::store::MemoryStore::new(local_peer_id),
            ),
            ping: ping::Behaviour::new(ping::Config::new()),
        };

        let swarm = SwarmBuilder::with_wasm_executor(transport, behaviour, local_peer_id).build();
        
        Ok(swarm)
    }

    fn initialize_web_p2p(mut p2p_state: ResMut<P2PState>, mut network_state: ResMut<NetworkState>) {
        info!("Initializing Web P2P networking with libp2p...");
        
        // Set up relay connection for WebRTC connectivity
        if let Ok(relay_addr) = "/ip4/127.0.0.1/tcp/4001/ws".parse::<Multiaddr>() {
            p2p_state.relay_address = Some(relay_addr);
        }
        
        network_state.connection_status = ConnectionStatus::Connecting;
        p2p_state.is_active = true;
        
        info!("Web P2P initialized, attempting to connect to relay...");
    }

    pub fn handle_network_events(
        mut _events: EventWriter<NetworkEvent>,
        mut _network_state: ResMut<NetworkState>,
    ) {
        // Handle libp2p swarm events
        // This would process incoming connections, messages, etc.
        // Implementation depends on polling the swarm in an async context
    }

    pub fn sync_player_positions(
        _network_state: Res<NetworkState>,
        _local_players: Query<(&crate::player::Player, &Transform), With<crate::player::LocalPlayer>>,
    ) {
        // Sync player positions via libp2p gossipsub or direct messaging
        // This would send position updates to connected peers
    }

    pub fn broadcast_game_state(_network_state: Res<NetworkState>, _players: Query<&crate::player::Player>) {
        // Broadcast game state to all connected peers
    }

    pub fn display_connection_info(
        _network_state: Res<NetworkState>,
        mut _timer: ResMut<ConnectionInfoTimer>,
        _time: Res<Time>,
    ) {
        // Display connection status and peer information
    }

    pub fn start_hosting() -> Result<(), Box<dyn std::error::Error>> {
        info!("Starting to host game in web environment");
        Ok(())
    }

    pub fn join_game(_peer_id: String) -> Result<(), Box<dyn std::error::Error>> {
        info!("Joining game in web environment");
        Ok(())
    }

    pub fn leave_game() {
        info!("Leaving game in web environment");
    }

    pub fn send_player_movement(_player_id: u64, _position: Vec3, _velocity: Vec3) {
        // Send player movement via libp2p
    }
}

#[cfg(target_arch = "wasm32")]
pub use web_networking::*;

#[cfg(target_arch = "wasm32")]
pub fn broadcast_game_state(
    _network_state: bevy::prelude::Res<NetworkState>,
    _players: bevy::prelude::Query<&crate::player::Player>,
) {
    // No-op in WASM
}

#[cfg(target_arch = "wasm32")]
#[derive(bevy::prelude::Resource)]
pub struct ConnectionInfoTimer(pub bevy::prelude::Timer);

#[cfg(target_arch = "wasm32")]
pub fn display_connection_info(
    _network_state: bevy::prelude::Res<NetworkState>,
    mut timer: bevy::prelude::ResMut<ConnectionInfoTimer>,
    time: bevy::prelude::Res<bevy::prelude::Time>,
) {
    timer.0.tick(time.delta());
    
    if timer.0.just_finished() {
        bevy::prelude::info!("WASM build - P2P networking not available");
    }
}

#[cfg(target_arch = "wasm32")]
pub fn start_hosting() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    Err("P2P hosting not available in WASM".into())
}

#[cfg(target_arch = "wasm32")]
pub fn join_game(_peer_id: String) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    Err("P2P joining not available in WASM".into())
}

#[cfg(target_arch = "wasm32")]
pub fn leave_game() {
    // No-op in WASM
}

#[cfg(target_arch = "wasm32")]
pub fn send_player_movement(_player_id: u64, _position: bevy::prelude::Vec3) {
    // No-op in WASM
}

#[cfg(target_arch = "wasm32")]
pub fn update_ai_players() {}

#[cfg(target_arch = "wasm32")]
pub fn spawn_ai_player(commands: &mut bevy::prelude::Commands, id: u64, position: bevy::prelude::Vec3) {
    use bevy::prelude::*;
    use crate::player::Player;
    
    // Create a simple AI player entity with all required components
    commands.spawn((
        // Basic transform and spatial bundle
        Transform::from_translation(position),
        Visibility::default(),
        // Player component
        Player {
            id,
            name: format!("AI Player {}", id),
            is_seeker: false,
            is_found: false,
            is_hidden: false,
            is_interacting: false,
            speed: 50.0,
        },
        // AI marker
        AIPlayer,
    ));
    
    info!("Spawned AI player {} at position {:?}", id, position);
}
