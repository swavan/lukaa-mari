# Android Development Setup for Lukaa Mari

This guide will help you build and run the Lukaa Mari hide-and-seek game on Android devices.

## Prerequisites

### 1. Install Android Studio
Download and install [Android Studio](https://developer.android.com/studio) which includes:
- Android SDK
- Android NDK
- Platform tools (adb, etc.)

### 2. Install Rust Android Targets
```bash
rustup target add aarch64-linux-android
rustup target add armv7-linux-androideabi
rustup target add x86_64-linux-android
rustup target add i686-linux-android
```

### 3. Install cargo-apk
```bash
cargo install cargo-apk
```

### 4. Set Environment Variables

#### macOS/Linux:
Add to your `~/.bashrc`, `~/.zshrc`, or `~/.profile`:
```bash
export ANDROID_HOME="$HOME/Library/Android/sdk"  # macOS
# export ANDROID_HOME="$HOME/Android/Sdk"        # Linux
export ANDROID_NDK_ROOT="$ANDROID_HOME/ndk/25.2.9519653"
export PATH="$ANDROID_HOME/platform-tools:$PATH"
```

#### Windows:
```cmd
set ANDROID_HOME=%USERPROFILE%\AppData\Local\Android\Sdk
set ANDROID_NDK_ROOT=%ANDROID_HOME%\ndk\25.2.9519653
set PATH=%ANDROID_HOME%\platform-tools;%PATH%
```

## Building for Android

### Option 1: Use the Build Script (Recommended)
```bash
./build-android.sh
```

### Option 2: Manual Build
```bash
# Build for ARM64 (modern devices)
cargo apk build --target aarch64-linux-android --release

# Build for ARM (older devices)
cargo apk build --target armv7-linux-androideabi --release
```

## Installing on Device

### 1. Enable Developer Options
- Go to Settings > About Phone
- Tap "Build Number" 7 times
- Go back to Settings > Developer Options
- Enable "USB Debugging"

### 2. Connect Device and Install
```bash
# Check if device is connected
adb devices

# Install the APK
adb install target/aarch64-linux-android/release/apk/lukaa-mari.apk
```

## Game Features on Android

### Touch Controls
- **Virtual Joystick** (bottom-left): Move your player around the 3D world
- **HIDE Button** (bottom-center): Hide in nearby houses during hiding phase
- **TAG Button** (bottom-right): Tag other players when you're the seeker
- **START Button** (top-right): Start the game when hosting

### Multiplayer on Mobile
- Press **H** on the virtual keyboard or use network button to host
- Share your IP address with friends
- Others can join using the **J** button or network controls
- All networking features work on mobile devices

### Optimizations for Mobile
- **Landscape Orientation**: Game is optimized for landscape play
- **Touch-Friendly UI**: Large buttons and intuitive controls
- **Performance**: Optimized 3D rendering for mobile GPUs
- **Battery Efficient**: Proper frame limiting and power management

## Troubleshooting

### Build Issues
1. **NDK not found**: Install NDK via Android Studio > SDK Manager > SDK Tools
2. **Target not found**: Run `rustup target add aarch64-linux-android`
3. **cargo-apk not found**: Run `cargo install cargo-apk`

### Device Issues
1. **Device not detected**: Enable USB Debugging and install device drivers
2. **Installation failed**: Uninstall old version first with `adb uninstall com.lukaaMari.hideandseek`
3. **App crashes**: Check device logs with `adb logcat`

### Performance Issues
1. **Low FPS**: Try the ARM build instead of ARM64
2. **Overheating**: Game will automatically adjust quality on mobile
3. **Battery drain**: Game includes power management features

## Development Tips

### Testing on Emulator
```bash
# Create Android emulator (optional)
avdmanager create avd -n test -k "system-images;android-30;google_apis;x86_64"
emulator -avd test

# Build for emulator
cargo apk build --target x86_64-linux-android
```

### Debugging
```bash
# View logs
adb logcat | grep lukaa_mari

# Forward network ports for multiplayer testing
adb forward tcp:8080 tcp:8080
```

## File Structure
```
android/
├── app/
│   ├── src/main/
│   │   ├── AndroidManifest.xml
│   │   └── res/
│   └── build.gradle
├── build.gradle
├── gradle.properties
└── settings.gradle
```

The game is now ready to run on Android phones and tablets with full touch support and networking capabilities!
