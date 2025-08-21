#!/bin/bash

# Build script for Lukaa Mari iOS version
# This script builds the Rust library and creates an iOS app

set -e

echo "📱 Building Lukaa Mari for iOS..."

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    echo "❌ Rust not found. Please install Rust from https://rustup.rs/"
    exit 1
fi

if ! command -v xcodebuild &> /dev/null; then
    echo "❌ Xcode not found. Please install Xcode from the App Store."
    exit 1
fi

# Add iOS targets if not already added
echo "🍎 Adding iOS targets..."
rustup target add aarch64-apple-ios

# Create output directory
mkdir -p target/ios

echo "🔨 Building Rust library for iOS..."

# Build just for device first to avoid simulator issues
echo "📱 Building for iOS device (ARM64)..."
cargo build --lib --target aarch64-apple-ios --release

if [ $? -ne 0 ]; then
    echo "❌ Device build failed!"
    exit 1
fi

echo "💻 Skipping simulator builds due to compatibility issues..."

# Create library directories
mkdir -p target/ios

# Copy device library only
echo "🔗 Copying device library..."
cp target/aarch64-apple-ios/release/liblukaa_mari.a target/ios/liblukaa_mari_device.a

# For now, just use device library (since simulator has issues)
echo "🔗 Creating library for Xcode..."
cp target/aarch64-apple-ios/release/liblukaa_mari.a target/ios/liblukaa_mari.a

echo "📱 Building iOS app with Xcode..."
cd ios

# Build for iOS device
xcodebuild -project LukaaMari.xcodeproj \
    -scheme LukaaMari \
    -configuration Release \
    -destination "generic/platform=iOS" \
    -archivePath ../target/ios/LukaaMari.xcarchive \
    archive

if [ $? -eq 0 ]; then
    # Export IPA
    xcodebuild -exportArchive \
        -archivePath ../target/ios/LukaaMari.xcarchive \
        -exportPath ../target/ios/ \
        -exportOptionsPlist ExportOptions.plist
fi

cd ..

echo "✅ iOS build complete!"
echo ""
echo "📱 iOS files generated:"
echo "   - Device Library: target/ios/liblukaa_mari_device.a"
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
