# iOS Development Setup for Lukaa Mari

This guide will help you build and run the Lukaa Mari hide-and-seek game on iPhone and iPad devices.

## Prerequisites

### 1. Install Xcode
Download and install [Xcode](https://apps.apple.com/us/app/xcode/id497799835) from the Mac App Store which includes:
- iOS SDK
- iOS Simulator
- Device management tools

### 2. Install Rust iOS Targets
```bash
rustup target add aarch64-apple-ios
rustup target add x86_64-apple-ios
rustup target add aarch64-apple-ios-sim
```

### 3. Apple Developer Account
- **Free Account**: Test on your own devices (limited to 3 devices, 7-day certificates)
- **Paid Account** ($99/year): Distribute on App Store, longer certificates

## Building for iOS

### Option 1: Use the Build Script (Recommended)
```bash
./build-ios.sh
```

### Option 2: Manual Build Steps

#### Step 1: Build Rust Libraries
```bash
# iOS Device (ARM64)
cargo build --lib --target aarch64-apple-ios --release

# iOS Simulator (Intel Macs)
cargo build --lib --target x86_64-apple-ios --release

# iOS Simulator (Apple Silicon)
cargo build --lib --target aarch64-apple-ios-sim --release
```

#### Step 2: Create Universal Simulator Library
```bash
lipo -create \
    target/x86_64-apple-ios/release/liblukaa_mari.a \
    target/aarch64-apple-ios-sim/release/liblukaa_mari.a \
    -output target/ios/liblukaa_mari_sim.a
```

#### Step 3: Open in Xcode
```bash
open ios/LukaaMari.xcodeproj
```

## Running on iOS Devices

### 1. iOS Simulator (Easy Testing)
1. Open `ios/LukaaMari.xcodeproj` in Xcode
2. Select an iOS Simulator (iPhone/iPad)
3. Click the ▶️ Run button
4. Game will launch in the simulator

### 2. Physical iOS Device
1. Connect your iPhone/iPad via USB
2. Open Xcode project
3. Select your device from the device list
4. **First time only**: 
   - Go to Settings > General > VPN & Device Management
   - Trust your developer certificate
5. Click Run to install and launch

### 3. Enable Developer Mode (iOS 16+)
For physical devices running iOS 16+:
1. Go to Settings > Privacy & Security > Developer Mode
2. Enable Developer Mode
3. Restart device when prompted

## Game Features on iOS

### Touch Controls (iPhone/iPad)
- **Virtual Joystick** (bottom-left): Move your player in 3D space
- **HIDE Button** (green, bottom-center): Hide in nearby houses
- **TAG Button** (red, bottom-right): Tag other players when seeking
- **START Button** (blue, top-right): Start multiplayer games

### iOS-Specific Optimizations
- **Portrait & Landscape**: Works in both orientations on iPad
- **Landscape Only**: iPhone optimized for landscape gaming
- **Metal Rendering**: Uses Apple's Metal API for best performance
- **Retina Display**: High-resolution graphics on all devices
- **Device Compatibility**: iPhone 6s and newer, all iPad models

### Multiplayer on iOS
- **Cross-Platform**: Play with Android and desktop users
- **Local Network**: Automatic discovery on same WiFi
- **Internet Play**: Connect via IP address
- **Host/Join**: Full hosting and joining capabilities

## Supported Devices

### iPhone
- iPhone 6s and newer
- iOS 13.0 or later
- Landscape orientation recommended

### iPad
- All iPad models from iPad Air 2 onwards
- iOS 13.0 or later
- Portrait and landscape orientations

### Performance Requirements
- **Minimum**: A9 chip or newer (iPhone 6s, iPad Air 2)
- **Recommended**: A12 chip or newer for best performance
- **Storage**: ~50MB for installation

## Troubleshooting

### Build Issues
1. **Xcode not found**: Install from Mac App Store
2. **Target not found**: Run `rustup target add aarch64-apple-ios`
3. **Linking errors**: Ensure latest Xcode Command Line Tools

### Device Issues
1. **"Untrusted Developer"**: Trust certificate in Settings
2. **"Developer Mode Required"**: Enable in Privacy & Security settings
3. **App crashes**: Check iOS version compatibility

### Performance Issues
1. **Low FPS**: Try on newer device or reduce graphics quality
2. **Overheating**: Game includes thermal management
3. **Battery drain**: Optimized for mobile power usage

### Xcode Issues
1. **Provisioning**: Automatic signing should work for personal devices
2. **Team ID**: Update in ExportOptions.plist for distribution
3. **Certificates**: Refresh in Xcode > Preferences > Accounts

## Development Workflow

### Testing
```bash
# Quick test in simulator
cargo build --lib --target x86_64-apple-ios --release
# Then run in Xcode with simulator

# Test on device
cargo build --lib --target aarch64-apple-ios --release  
# Then run in Xcode with device
```

### Distribution
For App Store or TestFlight distribution:
1. Update team ID in ExportOptions.plist
2. Use distribution certificate
3. Archive and export via Xcode

## Project Structure
```
ios/
├── LukaaMari.xcodeproj/
│   └── project.pbxproj
├── LukaaMari/
│   ├── main.m
│   └── Info.plist
└── ExportOptions.plist
```

The game is now fully compatible with iPhone and iPad, featuring touch controls optimized for iOS and supporting all modern iOS devices!
