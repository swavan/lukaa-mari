use bevy::prelude::*;

// Desktop networking - for Windows, macOS, Linux (and mobile platforms)
mod desktop_networking {
    use bevy::prelude::*;
    use std::collections::HashMap;
    use std::net::UdpSocket;
    use std::sync::{Arc, Mutex, LazyLock};
    use std::time::{Duration, Instant};
    use uuid::Uuid;
    use rand::Rng;

    // Global state for P2P networking
    pub static GAME_SOCKET: LazyLock<Arc<Mutex<Option<Arc<UdpSocket>>>>> = LazyLock::new(|| {
        Arc::new(Mutex::new(None))
    });

    pub static DISCOVERY_SOCKET: LazyLock<Arc<Mutex<Option<Arc<UdpSocket>>>>> = LazyLock::new(|| {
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
            // Generate a random port to avoid conflicts between instances
            let mut rng = rand::thread_rng();
            let game_port = rng.gen_range(7878..7900); // Random port between 7878-7899
            let discovery_port = 0;     // Will be set during initialization
            
            Self {
                local_peer_id: Uuid::new_v4().to_string(),
                local_ip: "127.0.0.1".to_string(),
                game_port,
                discovery_port,
                is_active: false,
                is_hosting: false,
                last_discovery: Instant::now(),
                discovery_interval: Duration::from_secs(3), // More frequent discovery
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
        pub game_started: bool,
        pub local_player_id: u64,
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

    #[derive(Resource)]
    pub struct ConnectionInfoTimer(pub Timer);

    impl Default for ConnectionInfoTimer {
        fn default() -> Self {
            Self(Timer::from_seconds(5.0, TimerMode::Repeating))
        }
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
            println!("🔧 NetworkingPlugin::build - Registering networking systems!");
            app.init_resource::<NetworkState>()
                .init_resource::<ServerState>()
                .init_resource::<P2PState>()
                .init_resource::<ConnectionInfoTimer>()
                .add_event::<NetworkEvent>()
                .add_systems(Startup, initialize_p2p_network)
                .add_systems(Update, (
                    handle_network_events,
                    receive_messages,
                    sync_player_positions,
                    broadcast_game_state,
                    display_connection_info,
                    update_ai_players,
                    cleanup_old_peers,
                ));
            println!("🔧 NetworkingPlugin::build - Systems registered successfully!");
        }
    }

    fn initialize_p2p_network(
        mut _network_state: ResMut<NetworkState>,
        mut p2p_state: ResMut<P2PState>,
    ) {
        println!("🚀 initialize_p2p_network - Starting P2P network initialization!");
        info!("🚀 initialize_p2p_network - Starting P2P network initialization!");
        p2p_state.is_active = true;
        // Don't auto-start discovery - let user decide when to start
        // network_state.connection_status = ConnectionStatus::Discovering;
        
        // Get local IP address
        if let Ok(local_ip) = get_local_ip() {
            p2p_state.local_ip = local_ip;
        }
        
        // Initialize game communication socket
        if let Ok(socket) = UdpSocket::bind(format!("0.0.0.0:{}", p2p_state.game_port)) {
            // Set socket to non-blocking mode to prevent UI freezing
            if let Err(e) = socket.set_nonblocking(true) {
                error!("Failed to set socket to non-blocking mode: {}", e);
            }
            let socket = Arc::new(socket);
            if let Ok(mut game_socket) = GAME_SOCKET.lock() {
                *game_socket = Some(socket);
            }
        }
        
        // Initialize discovery socket (use a consistent port range)
        let mut discovery_port = 8880; // Start with a base port
        let mut socket_created = false;
        
        // Try to bind to discovery ports 8880-8899
        for port in 8880..=8899 {
            if let Ok(discovery_socket) = UdpSocket::bind(format!("0.0.0.0:{}", port)) {
                if let Err(e) = discovery_socket.set_nonblocking(true) {
                    error!("Failed to set discovery socket to non-blocking mode: {}", e);
                }
                let discovery_socket = Arc::new(discovery_socket);
                if let Ok(mut disc_socket) = DISCOVERY_SOCKET.lock() {
                    *disc_socket = Some(discovery_socket);
                }
                discovery_port = port;
                socket_created = true;
                info!("Discovery socket initialized on port {}", port);
                break;
            }
        }
        
        if !socket_created {
            warn!("Failed to bind discovery socket on any port 8880-8899");
        }
        
        p2p_state.discovery_port = discovery_port;
        
        info!("P2P networking initialized on {}:{}", p2p_state.local_ip, p2p_state.game_port);
    }

    pub fn handle_network_events(
        mut events: EventWriter<NetworkEvent>,
        mut network_state: ResMut<NetworkState>,
        mut p2p_state: ResMut<P2PState>,
    ) {
        // Debug: Always log that the system is running
        if p2p_state.last_discovery.elapsed() >= Duration::from_secs(5) {
            info!("� handle_network_events: System running - Status: {:?}, P2P Active: {}", 
                  network_state.connection_status, p2p_state.is_active);
        }

        if !p2p_state.is_active {
            return;
        }

        // Only do peer discovery if user is explicitly discovering or hosting
        // Don't automatically discover peers when disconnected
        if network_state.connection_status == ConnectionStatus::Discovering ||
           network_state.connection_status == ConnectionStatus::Hosting {
            if p2p_state.last_discovery.elapsed() >= p2p_state.discovery_interval {
                info!("🔍 handle_network_events: Calling discover_peers for {:?}...", network_state.connection_status);
                discover_peers(&mut p2p_state, &mut network_state, &mut events);
                p2p_state.last_discovery = Instant::now();
            }
        }

        // Handle incoming messages
        receive_messages(network_state, events);
    }

    fn discover_peers(
        p2p_state: &mut P2PState,
        network_state: &mut NetworkState,
        events: &mut EventWriter<NetworkEvent>,
    ) {
        info!("🔍 discover_peers called with status: {:?}, is_hosting: {}", 
            network_state.connection_status, p2p_state.is_hosting);
        
        // Handle discovery messages on discovery socket
        if let Ok(discovery_socket_guard) = DISCOVERY_SOCKET.lock() {
            if let Some(discovery_socket) = discovery_socket_guard.as_ref() {
                let mut buf = [0u8; 1024];
                
                // Check for incoming discovery messages
                while let Ok((amt, src)) = discovery_socket.recv_from(&mut buf) {
                    let data = &buf[..amt];
                    let message = String::from_utf8_lossy(data);
                    info!("📨 Discovery received {} bytes from {}: {}", amt, src, message);
                    
                    if message.starts_with("LUKAA_MARI_DISCOVERY:") {
                        // Parse: LUKAA_MARI_DISCOVERY:peer_id:game_port
                        let parts: Vec<&str> = message.split(':').collect();
                        if parts.len() >= 3 {
                            let remote_peer_id = parts[1].to_string();
                            let remote_game_port = parts[2];
                            
                            info!("🎯 Found peer {} on port {}", remote_peer_id, remote_game_port);
                            
                            // If we're hosting, respond with our info
                            if network_state.connection_status == ConnectionStatus::Hosting {
                                info!("🏠 HOST: Received discovery from {}, sending response...", remote_peer_id);
                                let response = format!("LUKAA_MARI_HOST_RESPONSE:{}:{}", 
                                    p2p_state.local_peer_id, p2p_state.game_port);
                                    
                                // Send response back to the source
                                if let Err(e) = discovery_socket.send_to(response.as_bytes(), src) {
                                    warn!("🏠 HOST: Failed to send host response: {}", e);
                                } else {
                                    info!("📤 HOST: Sent host response to {}: {}", src, response);
                                }
                            } else {
                                info!("🔍 DISCOVERY: Ignoring discovery from {} (we're not hosting, status: {:?})", 
                                    remote_peer_id, network_state.connection_status);
                            }
                            
                            // If we're discovering, check for host responses
                            if network_state.connection_status == ConnectionStatus::Discovering {
                                // This is a discovery request from another client, ignore
                                continue;
                            }
                        }
                    } else if message.starts_with("LUKAA_MARI_HOST_RESPONSE:") {
                        // Parse: LUKAA_MARI_HOST_RESPONSE:peer_id:game_port
                        let parts: Vec<&str> = message.split(':').collect();
                        if parts.len() >= 3 {
                            let host_peer_id = parts[1].to_string();
                            let host_game_port = parts[2].to_string();
                            let host_address = format!("{}:{}", src.ip(), host_game_port);
                            
                            info!("🎯 Found host {} at {}", host_peer_id, host_address);
                            
                            // Add to discovered peers if not already present
                            if !network_state.discovered_peers.contains_key(&host_peer_id) {
                                network_state.discovered_peers.insert(host_peer_id.clone(), host_address.clone());
                                info!("➕ Added host {} at {} to discovered peers (total: {})", 
                                    host_peer_id, host_address, network_state.discovered_peers.len());
                                
                                events.send(NetworkEvent::PeerDiscovered { 
                                    peer_id: host_peer_id, 
                                    address: host_address 
                                });
                            }
                        }
                    }
                }
            }
        }
        
        // Send discovery requests if we're in discovering mode
        if network_state.connection_status == ConnectionStatus::Discovering {
            info!("🔍 DISCOVERY: Client is in discovering mode, using persistent discovery socket...");
            if let Ok(discovery_socket_guard) = DISCOVERY_SOCKET.lock() {
                if let Some(discovery_socket) = discovery_socket_guard.as_ref() {
                    // Client: Send discovery request to find hosts
                    let discovery_msg = format!("LUKAA_MARI_DISCOVERY:{}:{}", 
                        p2p_state.local_peer_id, p2p_state.game_port);
                    
                    info!("🔍 DISCOVERY: Sending discovery message: {}", discovery_msg);
                    
                    // Broadcast to discovery ports on localhost (for testing)
                    // In a real network, you'd broadcast to 255.255.255.255 or specific subnet
                    for port in 8880..=8899 {
                        match discovery_socket.send_to(
                            discovery_msg.as_bytes(), 
                            format!("127.0.0.1:{}", port)
                        ) {
                            Ok(bytes_sent) => {
                                info!("🔍 DISCOVERY: Sent {} bytes to 127.0.0.1:{}", bytes_sent, port);
                            }
                            Err(e) => {
                                warn!("🔍 DISCOVERY: Failed to send to port {}: {}", port, e);
                            }
                        }
                    }
                    
                    info!("🔍 Client sent discovery broadcast to discovery ports 8880-8899");
                } else {
                    warn!("🔍 DISCOVERY: Failed to access persistent discovery socket");
                }
            }
        }
    }

    fn receive_messages(
        mut network_state: ResMut<NetworkState>,
        mut _events: EventWriter<NetworkEvent>,
    ) {
        // Handle incoming UDP messages
        if let Ok(socket_guard) = GAME_SOCKET.lock() {
            if let Some(socket) = socket_guard.as_ref() {
                let mut buf = [0u8; 1024];
                
                // Non-blocking receive - will return immediately if no data
                match socket.recv_from(&mut buf) {
                    Ok((amt, src)) => {
                        let data = &buf[..amt];
                        let message = String::from_utf8_lossy(data);
                        info!("📨 Received {} bytes from {}: {}", amt, src, message);
                        
                        // Parse and handle message types
                        if message.starts_with("LUKAA_MARI_JOIN:") {
                            info!("🤝 JOIN message received from {}", src);
                            
                            // Extract player info and add to connected players
                            let player_id = rand::random::<u64>();
                            let peer_id = format!("peer_{}", src.port());
                            
                            network_state.connected_players.insert(player_id, NetworkPlayer {
                                id: player_id,
                                peer_id: peer_id.clone(),
                                position: Vec3::ZERO,
                                is_seeker: false,
                                is_hidden: false,
                            });
                            
                            info!("👥 Added player {} ({}), total players: {}", 
                                player_id, peer_id, network_state.connected_players.len());
                            
                            // Send welcome response
                            let welcome_msg = format!("LUKAA_MARI_WELCOME:Connected:PlayerId:{}", player_id);
                            if let Err(e) = socket.send_to(welcome_msg.as_bytes(), src) {
                                warn!("Failed to send welcome response: {}", e);
                            } else {
                                info!("✉️ Sent WELCOME response to {}", src);
                            }
                            
                            // Update host to Connected status when player joins
                            network_state.connection_status = ConnectionStatus::Connected;
                            info!("🎮 Host transitioned to Connected status after player joined");
                            
                        } else if message.starts_with("LUKAA_MARI_WELCOME:") {
                            info!("🎉 WELCOME message received from host {}", src);
                            
                            // Extract player ID if provided
                            if let Some(player_id_part) = message.split("PlayerId:").nth(1) {
                                if let Ok(player_id) = player_id_part.parse::<u64>() {
                                    network_state.local_player_id = player_id;
                                    info!("🆔 Assigned player ID: {}", player_id);
                                }
                            }
                            
                            // Update client to Connected status
                            network_state.connection_status = ConnectionStatus::Connected;
                            info!("🎮 Client transitioned to Connected status after welcome");
                            
                        } else if message.starts_with("LUKAA_MARI_GAME_START:") {
                            info!("🚀 GAME_START message received from host {}", src);
                            
                            // Start the game for this client
                            network_state.game_started = true;
                            info!("🎮 Game started! Players can now move and play hide-and-seek");
                        }
                    }
                    Err(e) => {
                        // For non-blocking sockets, this is expected when no data is available
                        if e.kind() != std::io::ErrorKind::WouldBlock {
                            warn!("Network receive error: {}", e);
                        }
                    }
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

    pub fn start_hosting() -> Result<u16, Box<dyn std::error::Error + Send + Sync>> {
        info!("🏠 Starting to host game - accepting players!");
        
        // The game socket should already be initialized in initialize_p2p_network
        // Just verify it exists and return the port being used
        if let Ok(game_socket) = GAME_SOCKET.lock() {
            if game_socket.is_some() {
                // Get the local address to confirm what port we're using
                if let Some(ref socket) = *game_socket {
                    if let Ok(local_addr) = socket.local_addr() {
                        let port = local_addr.port();
                        info!("🎯 SUCCESS: Using existing game socket on port {} (socket pre-initialized)", port);
                        return Ok(port);
                    }
                }
            }
        }
        
        info!("⚠️  FALLBACK: No existing game socket found, creating new one");
        
        // Fallback: If no socket exists, try to create one with a random port
        let mut rng = rand::thread_rng();
        let mut port = rng.gen_range(7878..7900);
        
        for _attempt in 0..10 {
            if let Ok(socket) = UdpSocket::bind(format!("0.0.0.0:{}", port)) {
                socket.set_nonblocking(true)?;
                
                // Store the socket globally
                if let Ok(mut game_socket) = GAME_SOCKET.lock() {
                    *game_socket = Some(Arc::new(socket));
                }
                
                info!("🎯 FALLBACK SUCCESS: Created new socket on port {}", port);
                return Ok(port);
            }
            port = rng.gen_range(7878..7900);
        }
        
        Err("Failed to bind to any available port".into())
    }

    pub fn join_game(host_address: String) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        info!("🤝 Attempting to join game at address: {}", host_address);
        
        // Parse the host address (should be in format "ip:port")
        let host_addr: std::net::SocketAddr = host_address.parse()
            .map_err(|e| format!("Invalid host address '{}': {}", host_address, e))?;
        
        // Create join message and send to game port
        if let Ok(join_socket) = UdpSocket::bind("0.0.0.0:0") {
            let _ = join_socket.set_nonblocking(true);
            
            // Create join message  
            let join_msg = format!("LUKAA_MARI_JOIN:{}:Player_{}", 
                host_address, 
                uuid::Uuid::new_v4().to_string()[..8].to_uppercase()
            );
            
            // Send join request directly to the host's address
            if let Err(e) = join_socket.send_to(join_msg.as_bytes(), host_addr) {
                warn!("Failed to send JOIN message to {}: {}", host_addr, e);
                return Err(format!("Failed to send join request: {}", e).into());
            } else {
                info!("✉️ Sent join request to host at {}", host_addr);
            }
        } else {
            return Err("Failed to create join socket".into());
        }
        
        Ok(())
    }

    pub fn leave_game() {
        info!("🚪 Leaving game and cleaning up connections...");
        
        // Close game socket
        if let Ok(mut game_socket) = GAME_SOCKET.lock() {
            *game_socket = None;
        }
        
        // Close discovery socket  
        if let Ok(mut discovery_socket) = DISCOVERY_SOCKET.lock() {
            *discovery_socket = None;
        }
        
        info!("✅ Successfully disconnected from game");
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

// Export the desktop networking module
pub use desktop_networking::*;
