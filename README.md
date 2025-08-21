# Lukaa Mari - 3D Hide and Seek Game

A multiplayer 3D hide-and-seek game built with Bevy Engine where one player tries to find all the other players hiding in a city with houses and streets. **Available for Desktop, Mobile, and Tablet devices!**

## Features

- **3D Environment**: Navigate through a procedurally generated city with houses, streets, and trees
- **Cross-Platform**: Runs on Windows, macOS, Linux, **Android**, and **iOS**
- **Touch Controls**: Full touch support for mobile devices with virtual joystick and buttons
- **Multiplayer Support**: **2-20 players** in local and networked multiplayer games
- **Dynamic Gameplay**: 
  - Hiding phase (30 seconds) where players find houses to hide in
  - Seeking phase (3 minutes) where the seeker tries to find all hidden players
  - Win conditions for both seekers and hiders
- **Smart Player Management**: Automatic AI players to reach minimum, prevents overcrowding at maximum

## Quick Start

### Desktop
```bash
git clone <repository-url>
cd lukaa-mari
cargo run
```

### Android
```bash
# Install Android tools (see ANDROID_SETUP.md for details)
./build-android.sh
adb install target/aarch64-linux-android/release/apk/lukaa-mari.apk
```

### iOS (iPhone/iPad)
```bash
# Install Xcode and iOS tools (see IOS_SETUP.md for details)
./build-ios.sh
# Then open ios/LukaaMari.xcodeproj in Xcode and run
```

### 🐳 Docker Container (Any Platform)
```bash
# Quick container deployment
./docker-deploy.sh run

# Game available at: http://localhost
# See DOCKER_DEPLOYMENT.md for advanced options
```

## How to Play

### Desktop Controls
- **WASD** / **Arrow Keys**: Move player
- **H**: Hide in a house (during hiding phase) / Host game (in lobby)
- **F**: Tag other players (when seeking)
- **J**: Join game
- **D**: Disconnect from game
- **SPACE**: Start game (when hosting)
- **R**: Restart game (after game over)

### Mobile Controls (Android/iOS)
- **Virtual Joystick** (bottom-left): Move your player around the 3D world
- **HIDE Button** (green, bottom-center): Hide in nearby houses
- **TAG Button** (red, bottom-right): Tag other players when seeking
- **START Button** (blue, top-right): Start the game when hosting
- **Network Buttons**: Host/Join multiplayer games

## Game Phases

1. **Lobby**: Players can join/leave (2-20 players), host can start the game
2. **Hiding Phase** (30 seconds): All players except the seeker find houses to hide in
3. **Seeking Phase** (3 minutes): The seeker tries to find and tag all hidden players
4. **Game Over**: Either the seeker finds everyone or time runs out

### Player Management
- **Minimum Players**: 2 players required to start a game
- **Maximum Players**: 20 players maximum for optimal performance
- **AI Players**: Automatically added if below minimum, removed if above maximum
- **Cross-Platform**: Mix of desktop and mobile players in the same game

## Mobile Development

### Android Development
1. **Quick Setup**: Run `./build-android.sh` (automated script)
2. **Manual Setup**: See [ANDROID_SETUP.md](ANDROID_SETUP.md) for detailed instructions
3. **Requirements**: Android Studio, NDK, cargo-apk

### iOS Development (iPhone/iPad)
1. **Quick Setup**: Run `./build-ios.sh` (automated script)
2. **Manual Setup**: See [IOS_SETUP.md](IOS_SETUP.md) for detailed instructions  
3. **Requirements**: Xcode, iOS SDK, Apple Developer Account

### Installing on Devices
```bash
# Android
adb install target/aarch64-linux-android/release/apk/lukaa-mari.apk

# iOS - Open ios/LukaaMari.xcodeproj in Xcode, connect device, and click Run
```

### Mobile Features
- **Touch-Optimized UI**: Large buttons designed for fingers
- **Universal Support**: iPhone, iPad, and Android devices
- **Landscape/Portrait**: Optimized orientations for each device
- **Cross-Platform Multiplayer**: Play with desktop and mobile users
- **Performance Optimized**: Efficient 3D rendering for mobile GPUs
- **Battery Management**: Smart power usage for longer gameplay

## Technical Details

- Built with **Bevy 0.16.1** game engine
- 3D graphics with PBR materials and dynamic lighting
- Cross-platform: Windows, macOS, Linux, **Android**, **iOS**, **Web Browsers**
- **WebAssembly (WASM)**: Near-native performance in browsers
- **WebGL2**: Hardware-accelerated 3D graphics for web
- Touch input support with virtual controls for mobile
- Networking infrastructure ready for real-time multiplayer (WebSocket support)
- Procedural world generation with varied house designs
- Component-based ECS architecture

## Building and Running

### Prerequisites
- Rust (latest stable version)
- Cargo

### Installation
```bash
git clone <repository-url>
cd lukaa-mari
cargo run
```

### Dependencies
All dependencies are managed through Cargo.toml including:
- Bevy for game engine and 3D rendering
- Tokio for async networking
- Serde for data serialization
- Rand for procedural generation

## Network Architecture

The game includes a networking layer that supports:
- Host/client architecture
- Real-time player position synchronization
- Game state broadcasting
- Connection management with status tracking

### Current Implementation
- Local multiplayer simulation with AI players
- Basic connection UI and controls
- Foundation for WebSocket-based real networking

### Future Enhancements
- Full WebSocket server implementation
- Cross-platform network discovery
- Room-based matchmaking
- Spectator mode

## Contributing

This is a learning project demonstrating 3D game development with Bevy and multiplayer game architecture. Feel free to experiment with the code and suggest improvements!
