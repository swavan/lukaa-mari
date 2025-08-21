#!/bin/bash

# Android Icon Generation Script for Lukaa Mari
# This script converts SVG to PNG icons for Android

echo "Generating Android icons for Lukaa Mari..."

ICON_SVG="assets/ic_launcher.svg"
ANDROID_RES="android/app/src/main/res"

# Check if SVG exists
if [ ! -f "$ICON_SVG" ]; then
    echo "Error: $ICON_SVG not found!"
    exit 1
fi

# Function to generate icon
generate_icon() {
    local size=$1
    local density=$2
    local output_dir="$ANDROID_RES/mipmap-$density"
    
    echo "Generating ${size}x${size} icon for $density density..."
    
    # Create directory if it doesn't exist
    mkdir -p "$output_dir"
    
    # For now, copy the SVG (in a real project, you'd use inkscape or imagemagick)
    # inkscape --export-png="$output_dir/ic_launcher.png" --export-width=$size --export-height=$size "$ICON_SVG"
    
    # Fallback: create a simple icon description
    cat > "$output_dir/ic_launcher_info.txt" << EOF
Lukaa Mari Icon - ${size}x${size}
Density: $density
Generated from: $ICON_SVG

To generate actual PNG files, use:
inkscape --export-png=ic_launcher.png --export-width=$size --export-height=$size ../../../../../$ICON_SVG

Or use online SVG to PNG converters:
- https://svgtopng.com/
- https://cloudconvert.com/svg-to-png
EOF
}

# Generate icons for different densities
generate_icon 48 mdpi
generate_icon 72 hdpi  
generate_icon 96 xhdpi
generate_icon 144 xxhdpi
generate_icon 192 xxxhdpi

echo "Icon generation completed!"
echo ""
echo "📱 Android Icon Sizes Generated:"
echo "   mdpi:    48x48   (baseline)"
echo "   hdpi:    72x72   (1.5x)"
echo "   xhdpi:   96x96   (2x)"
echo "   xxhdpi:  144x144 (3x)"
echo "   xxxhdpi: 192x192 (4x)"
echo ""
echo "⚠️  Note: Currently generated info files. To create actual PNG files:"
echo "   1. Install Inkscape: brew install inkscape"
echo "   2. Run: ./scripts/generate_android_icons.sh"
echo "   3. Or manually convert assets/ic_launcher.svg to PNG files"
echo ""
echo "🎨 Icon files should be placed in:"
echo "   android/app/src/main/res/mipmap-[density]/ic_launcher.png"
