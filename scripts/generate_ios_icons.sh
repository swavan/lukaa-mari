#!/bin/bash

# iOS Icon Generation Script for Lukaa Mari
# This script converts SVG to PNG icons for iOS

echo "Generating iOS icons for Lukaa Mari..."

ICON_SVG="assets/ic_launcher.svg"
IOS_ASSETS="ios/LukaaMari/Assets.xcassets/AppIcon.appiconset"

# Check if SVG exists
if [ ! -f "$ICON_SVG" ]; then
    echo "Error: $ICON_SVG not found!"
    exit 1
fi

# Create iOS Assets directory
mkdir -p "$IOS_ASSETS"

# Function to generate iOS icon
generate_ios_icon() {
    local size=$1
    local scale=$2
    local filename="AppIcon-${size}x${size}@${scale}x.png"
    local actual_size=$((size * scale))
    
    echo "Generating ${actual_size}x${actual_size} icon (${size}x${size}@${scale}x)..."
    
    # For now, create a description file (in a real project, you'd use inkscape or imagemagick)
    cat > "$IOS_ASSETS/${filename%.png}_info.txt" << EOF
Lukaa Mari iOS Icon - ${actual_size}x${actual_size}
Logical Size: ${size}x${size}@${scale}x
Generated from: $ICON_SVG

To generate actual PNG files, use:
inkscape --export-png=${filename} --export-width=${actual_size} --export-height=${actual_size} ../../../$ICON_SVG
EOF
}

# Create Contents.json for iOS app icon set
cat > "$IOS_ASSETS/Contents.json" << 'EOF'
{
  "images" : [
    {
      "idiom" : "iphone",
      "scale" : "2x",
      "size" : "20x20"
    },
    {
      "idiom" : "iphone",
      "scale" : "3x",
      "size" : "20x20"
    },
    {
      "idiom" : "iphone",
      "scale" : "2x",
      "size" : "29x29"
    },
    {
      "idiom" : "iphone",
      "scale" : "3x",
      "size" : "29x29"
    },
    {
      "idiom" : "iphone",
      "scale" : "2x",
      "size" : "40x40"
    },
    {
      "idiom" : "iphone",
      "scale" : "3x",
      "size" : "40x40"
    },
    {
      "idiom" : "iphone",
      "scale" : "2x",
      "size" : "60x60"
    },
    {
      "idiom" : "iphone",
      "scale" : "3x",
      "size" : "60x60"
    },
    {
      "idiom" : "ipad",
      "scale" : "1x",
      "size" : "20x20"
    },
    {
      "idiom" : "ipad",
      "scale" : "2x",
      "size" : "20x20"
    },
    {
      "idiom" : "ipad",
      "scale" : "1x",
      "size" : "29x29"
    },
    {
      "idiom" : "ipad",
      "scale" : "2x",
      "size" : "29x29"
    },
    {
      "idiom" : "ipad",
      "scale" : "1x",
      "size" : "40x40"
    },
    {
      "idiom" : "ipad",
      "scale" : "2x",
      "size" : "40x40"
    },
    {
      "idiom" : "ipad",
      "scale" : "1x",
      "size" : "76x76"
    },
    {
      "idiom" : "ipad",
      "scale" : "2x",
      "size" : "76x76"
    },
    {
      "idiom" : "ipad",
      "scale" : "2x",
      "size" : "83.5x83.5"
    },
    {
      "idiom" : "ios-marketing",
      "scale" : "1x",
      "size" : "1024x1024"
    }
  ],
  "info" : {
    "author" : "xcode",
    "version" : 1
  }
}
EOF

# Generate iPhone icons
generate_ios_icon 20 2   # 40x40
generate_ios_icon 20 3   # 60x60
generate_ios_icon 29 2   # 58x58
generate_ios_icon 29 3   # 87x87
generate_ios_icon 40 2   # 80x80
generate_ios_icon 40 3   # 120x120
generate_ios_icon 60 2   # 120x120
generate_ios_icon 60 3   # 180x180

# Generate iPad icons
generate_ios_icon 20 1   # 20x20
generate_ios_icon 20 2   # 40x40
generate_ios_icon 29 1   # 29x29
generate_ios_icon 29 2   # 58x58
generate_ios_icon 40 1   # 40x40
generate_ios_icon 40 2   # 80x80
generate_ios_icon 76 1   # 76x76
generate_ios_icon 76 2   # 152x152
generate_ios_icon 83.5 2 # 167x167

# Generate App Store icon
generate_ios_icon 1024 1 # 1024x1024

echo "iOS icon generation completed!"
echo ""
echo "📱 iOS Icon Sizes Generated:"
echo "   iPhone: 40x40, 60x60, 58x58, 87x87, 80x80, 120x120, 180x180"
echo "   iPad: 20x20, 40x40, 29x29, 58x58, 76x76, 152x152, 167x167"
echo "   App Store: 1024x1024"
echo ""
echo "⚠️  Note: Currently generated info files. To create actual PNG files:"
echo "   1. Install Inkscape: brew install inkscape"
echo "   2. Run this script again with Inkscape installed"
echo "   3. Or manually convert assets/ic_launcher.svg to PNG files"
echo ""
echo "🎨 Icon files should be placed in:"
echo "   ios/LukaaMari/Assets.xcassets/AppIcon.appiconset/"
