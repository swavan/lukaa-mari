# App Icon and Assets Guide

This guide explains how to use the animated SVG icon and generate app icons for Lukaa Mari across different platforms.

## 🎨 Created Assets

### Main Animated Icon
- **File**: `assets/app_icon.svg`
- **Type**: Animated SVG with CSS animations
- **Features**: 
  - Animated seeker moving in search pattern
  - Pulsing search effect around seeker
  - Hiding player with opacity animation
  - Swaying trees
  - Sparkling effects
  - Glowing border animation

### Static App Icon
- **File**: `assets/app_icon_static.svg`
- **Type**: Static SVG (no animations)
- **Purpose**: High-resolution version for icon generation
- **Size**: 1024x1024 optimized for scaling

### Launcher Icon Template
- **File**: `assets/ic_launcher.svg`
- **Type**: Simple, clean SVG optimized for small sizes
- **Purpose**: Template for generating platform-specific app icons
- **Size**: 192x192 with simplified design for clarity

## 🛠 Icon Generation

### Android Icons

#### Automatic Generation
```bash
./scripts/generate_android_icons.sh
```

#### Manual Generation (requires Inkscape)
```bash
# Install Inkscape
brew install inkscape

# Generate different density icons
inkscape --export-png=android/app/src/main/res/mipmap-mdpi/ic_launcher.png --export-width=48 --export-height=48 assets/ic_launcher.svg
inkscape --export-png=android/app/src/main/res/mipmap-hdpi/ic_launcher.png --export-width=72 --export-height=72 assets/ic_launcher.svg
inkscape --export-png=android/app/src/main/res/mipmap-xhdpi/ic_launcher.png --export-width=96 --export-height=96 assets/ic_launcher.svg
inkscape --export-png=android/app/src/main/res/mipmap-xxhdpi/ic_launcher.png --export-width=144 --export-height=144 assets/ic_launcher.svg
inkscape --export-png=android/app/src/main/res/mipmap-xxxhdpi/ic_launcher.png --export-width=192 --export-height=192 assets/ic_launcher.svg
```

#### Android Icon Sizes
- **mdpi**: 48x48px (baseline density)
- **hdpi**: 72x72px (1.5x)
- **xhdpi**: 96x96px (2x)
- **xxhdpi**: 144x144px (3x)
- **xxxhdpi**: 192x192px (4x)

### iOS Icons

#### Automatic Generation
```bash
./scripts/generate_ios_icons.sh
```

#### Manual Generation (requires Inkscape)
```bash
# iPhone icons
inkscape --export-png=ios/LukaaMari/Assets.xcassets/AppIcon.appiconset/AppIcon-20x20@2x.png --export-width=40 --export-height=40 assets/ic_launcher.svg
inkscape --export-png=ios/LukaaMari/Assets.xcassets/AppIcon.appiconset/AppIcon-20x20@3x.png --export-width=60 --export-height=60 assets/ic_launcher.svg
# ... (continue for all sizes)

# App Store icon
inkscape --export-png=ios/LukaaMari/Assets.xcassets/AppIcon.appiconset/AppIcon-1024x1024@1x.png --export-width=1024 --export-height=1024 assets/ic_launcher.svg
```

#### iOS Icon Sizes
- **iPhone**: 40x40, 60x60, 58x58, 87x87, 80x80, 120x120, 180x180
- **iPad**: 20x20, 40x40, 29x29, 58x58, 76x76, 152x152, 167x167
- **App Store**: 1024x1024

## 🎮 In-Game Integration

### Animated Title
The game now features an animated title with:
- **Pulsing colors**: Golden text that pulses with different shades
- **House emojis**: 🏠 symbols flanking the title
- **Smooth transitions**: Color changes synchronized with game timer

### Implementation
```rust
// Component for animated title
#[derive(Component)]
struct AnimatedTitle {
    timer: Timer,
}

// Animation system
fn animate_title(
    time: Res<Time>,
    mut title_query: Query<(&mut AnimatedTitle, &mut TextColor), With<GameTitle>>,
) {
    // Creates pulsing color effect
}
```

## 🎨 Design Elements

### Color Palette
- **Sky Blue**: `#87CEEB` to `#4682B4` (radial gradient)
- **Ground Green**: `#90EE90` to `#228B22` (linear gradient)
- **House Beige**: `#F5DEB3` to `#DEB887` (warm house colors)
- **Roof Brown**: `#CD853F` to `#A0522D` (earthy roof tones)
- **Player Pink**: `#FFB6C1` to `#FF69B4` (hiding player)
- **Seeker Green**: `#98FB98` to `#32CD32` (seeking player)
- **Accent Gold**: `#FFD700` (sparkles, search effects)

### Visual Elements
1. **Houses**: Two different sized houses with doors and windows
2. **Trees**: Animated swaying trees with brown trunks
3. **Players**: Simplified capsule-shaped characters
4. **Search Effect**: Expanding golden circle around seeker
5. **Background**: Circular sky with ground ellipse
6. **Typography**: Bold, clear fonts for readability

## 📱 Platform Integration

### Android
- Icons placed in `android/app/src/main/res/mipmap-*/`
- Referenced in `AndroidManifest.xml` as `@mipmap/ic_launcher`
- Supports adaptive icons (can be enhanced with background/foreground layers)

### iOS
- Icons in `ios/LukaaMari/Assets.xcassets/AppIcon.appiconset/`
- Configured in `Info.plist` with `CFBundleIcons`
- Supports all device types (iPhone, iPad, Apple Watch, Car Play)

### Desktop
- Window icon can be set programmatically in Bevy
- SVG can be used directly for scalable window icons

## 🔧 Development Workflow

### Testing Icons
1. **Android**: Use `adb install` to test APK with new icons
2. **iOS**: Build and run in Xcode simulator/device
3. **Desktop**: Run `cargo run` to see in-game animations

### Icon Updates
1. Edit `assets/ic_launcher.svg` for design changes
2. Run generation scripts to update all platform icons
3. Rebuild and deploy to test changes

### Online Tools (Alternative)
If Inkscape is not available:
- [SVGtoPNG.com](https://svgtopng.com/)
- [CloudConvert](https://cloudconvert.com/svg-to-png)
- [RealFaviconGenerator](https://realfavicongenerator.net/)

## 🚀 Next Steps

### Enhancements
1. **Adaptive Icons**: Create Android adaptive icon with background/foreground
2. **Launch Screens**: Use SVG elements for app launch screens
3. **In-Game Logos**: Add animated logo to main menu
4. **Loading Animations**: Use SVG animations during game loading

### Advanced Features
1. **Platform Themes**: Different icon variants for light/dark modes
2. **Seasonal Icons**: Holiday-themed variations
3. **Achievement Badges**: SVG-based achievement graphics
4. **Dynamic Icons**: iOS shortcuts with custom icons

The animated SVG system provides a cohesive visual identity across all platforms while maintaining the playful hide-and-seek theme of Lukaa Mari!
