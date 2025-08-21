#!/bin/bash

# Android Build Script for Lukaa Mari Hide and Seek Game

echo "🎮 Building Lukaa Mari for Android..."

# Check if required tools are installed
if ! command -v cargo &> /dev/null; then
    echo "❌ Cargo not found. Please install Rust first."
    exit 1
fi

# Add Android targets if not already added
echo "📱 Adding Android targets..."
rustup target add aarch64-linux-android
rustup target add armv7-linux-androideabi
rustup target add x86_64-linux-android
rustup target add i686-linux-android

# Install cargo-apk if not already installed
if ! command -v cargo-apk &> /dev/null; then
    echo "📦 Installing cargo-apk..."
    cargo install cargo-apk
fi

# Set up Android environment variables (modify these paths according to your setup)
export ANDROID_HOME="$HOME/Library/Android/sdk"
export ANDROID_NDK_ROOT="$ANDROID_HOME/ndk/25.2.9519653"

# Check if Android SDK/NDK are available
if [ ! -d "$ANDROID_HOME" ]; then
    echo "⚠️  Android SDK not found at $ANDROID_HOME"
    echo "   Please install Android Studio or Android SDK"
    echo "   Expected locations:"
    echo "   - macOS: ~/Library/Android/sdk"
    echo "   - Linux: ~/Android/Sdk"
    echo "   - Windows: %USERPROFILE%\\AppData\\Local\\Android\\Sdk"
fi

if [ ! -d "$ANDROID_NDK_ROOT" ]; then
    echo "⚠️  Android NDK not found at $ANDROID_NDK_ROOT"
    echo "   Please install Android NDK via Android Studio SDK Manager"
fi

# Build for Android (ARM64 - most common for modern devices)
echo "🔨 Building for Android ARM64..."
cargo apk build --target aarch64-linux-android --release

# Build for Android ARM (for older devices)
echo "🔨 Building for Android ARM..."
cargo apk build --target armv7-linux-androideabi --release

echo "✅ Build complete!"
echo ""
echo "📱 APK files generated:"
echo "   - ARM64: target/aarch64-linux-android/release/apk/lukaa-mari.apk"
echo "   - ARM:   target/armv7-linux-androideabi/release/apk/lukaa-mari.apk"
echo ""
echo "📲 To install on device:"
echo "   adb install target/aarch64-linux-android/release/apk/lukaa-mari.apk"
echo ""
echo "🎉 Ready to play Hide and Seek on Android!"
