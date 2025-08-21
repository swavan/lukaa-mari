#!/bin/bash

# iOS Build Scr# Build just for device first to avoid simulator issues
echo "📱 Building for iOS device (ARM64)..."
cargo build --lib --target aarch64-apple-ios --release

if [ $? -ne 0 ]; then
    echo "❌ Device build failed!"
    exit 1
fi

echo "💻 Skipping simulator builds due to tracing-oslog compatibility issues..."aa Mari Hide and Seek Game

echo "📱 Building Lukaa Mari for iOS..."

# Check if required tools are installed
if ! command -v cargo &> /dev/null; then
    echo "❌ Cargo not found. Please install Rust first."
    exit 1
fi

if ! command -v xcodebuild &> /dev/null; then
    echo "❌ Xcode not found. Please install Xcode from the App Store."
    exit 1
fi

# Add iOS targets if not already added
echo "🍎 Adding iOS targets..."
rustup target add aarch64-apple-ios
rustup target add x86_64-apple-ios
rustup target add aarch64-apple-ios-sim

# Create output directory
mkdir -p target/ios

echo "🔨 Building Rust library for iOS..."

# Build for iOS device (ARM64)
echo "📱 Building for iOS device (ARM64)..."
cargo build --lib --target aarch64-apple-ios --release

# Build for iOS simulator (x86_64 - Intel Macs)
echo "💻 Building for iOS Simulator (x86_64)..."
cargo build --lib --target x86_64-apple-ios --release

# Build for iOS simulator (ARM64 - Apple Silicon Macs)  
echo "💻 Building for iOS Simulator (ARM64)..."
cargo build --lib --target aarch64-apple-ios-sim --release

# Create universal library for simulator
echo "🔗 Creating universal simulator library..."
lipo -create \
    target/x86_64-apple-ios/release/liblukaa_mari.a \
    target/aarch64-apple-ios-sim/release/liblukaa_mari.a \
    -output target/ios/liblukaa_mari_sim.a

# Copy device library
cp target/aarch64-apple-ios/release/liblukaa_mari.a target/ios/liblukaa_mari_device.a

echo "📱 Building iOS app with Xcode..."
cd ios

# Build for iOS device
xcodebuild -project LukaaMari.xcodeproj \
    -scheme LukaaMari \
    -configuration Release \
    -destination "generic/platform=iOS" \
    -archivePath ../target/ios/LukaaMari.xcarchive \
    archive

# Export IPA
xcodebuild -exportArchive \
    -archivePath ../target/ios/LukaaMari.xcarchive \
    -exportPath ../target/ios/ \
    -exportOptionsPlist ExportOptions.plist

cd ..

echo "✅ iOS build complete!"
echo ""
echo "📱 iOS files generated:"
echo "   - Device Library: target/ios/liblukaa_mari_device.a"
echo "   - Simulator Library: target/ios/liblukaa_mari_sim.a"
echo "   - iOS Archive: target/ios/LukaaMari.xcarchive"
echo "   - IPA File: target/ios/LukaaMari.ipa"
echo ""
echo "📲 To install on device:"
echo "   1. Open ios/LukaaMari.xcodeproj in Xcode"
echo "   2. Connect your iOS device"
echo "   3. Select your device as target"
echo "   4. Click 'Run' button"
echo ""
echo "🎉 Ready to play Hide and Seek on iPhone/iPad!"
