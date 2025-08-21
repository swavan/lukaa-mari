# Player Management Update

## Overview
Updated Lukaa Mari to support **2-20 players** with intelligent player management.

## New Features

### Player Limits
- **Minimum Players**: 2 players required to start a game
- **Maximum Players**: 20 players maximum for optimal performance and networking
- **Dynamic UI**: Shows current player count and status (e.g., "4/20 players")

### Game Balance
- **Hiding Time**: 30 seconds for players to find hiding spots
- **Seeking Time**: 3 minutes (180 seconds) for seeker to find all players
- **Optimized for larger groups**: Longer seeking time accommodates more players

### Smart AI Management
- **Auto-Fill**: Automatically spawns AI players if below minimum (2 players)
- **Auto-Remove**: Removes excess AI players if above maximum (20 players)  
- **Lobby Only**: AI management only happens in lobby phase
- **Cross-Platform**: Works with desktop and mobile players

### Enhanced UI Messages
- **Lobby Status**: 
  - "Players: 1/20 (Need 2 to start)" - below minimum
  - "Players: 5/20 (Ready to start!)" - ready to play
  - "Players: 21/20 (TOO MANY! Max 20)" - above maximum
- **Real-time Updates**: Player count updates as players join/leave

## Technical Implementation

### Constants Added
```rust
pub const MIN_PLAYERS: usize = 2;
pub const MAX_PLAYERS: usize = 20;
pub const HIDING_TIME: f32 = 30.0;
pub const SEEKING_TIME: f32 = 180.0;
```

### New Systems
1. **monitor_player_count()**: Enforces maximum player limit
2. **ensure_minimum_players()**: Adds AI players if needed
3. **Enhanced lobby validation**: Prevents game start if player count invalid

### Game Flow
1. **Lobby Phase**: 
   - Shows player count: "X/20 players"
   - Requires 2-20 players to start
   - Auto-adds AI if < 2 players
   - Auto-removes AI if > 20 players

2. **Game Start**: 
   - Only allows start with 2-20 players
   - Randomly selects one player as seeker
   - Others become hiders

3. **Hiding Phase**: 
   - 30 seconds for all hiders to find houses
   - Timer displayed clearly

4. **Seeking Phase**: 
   - 3 minutes for seeker to find all hiders
   - Scales well with more players

## Benefits

### Scalability
- **Small Groups**: Works great with just 2 friends
- **Large Groups**: Supports up to 20 players for parties/events
- **Auto-Balance**: AI fills gaps for solo testing

### Performance
- **Mobile Optimized**: 20 player limit prevents mobile performance issues
- **Network Friendly**: Reasonable limit for multiplayer networking
- **Battery Efficient**: Prevents excessive CPU/GPU usage on mobile

### User Experience
- **Clear Feedback**: Always shows current player status
- **No Empty Games**: Minimum ensures always playable
- **No Overcrowding**: Maximum prevents chaos and performance issues

## Cross-Platform Support
- **Desktop**: Full keyboard controls, can host large games
- **Android**: Touch controls, joins seamlessly with desktop players  
- **iOS**: Touch controls, same multiplayer compatibility
- **Mixed Groups**: Desktop and mobile players in same game

## Game Balance for Different Group Sizes

### 2-4 Players
- **Seeking Time**: 3 minutes (plenty of time)
- **Hiding Spots**: Many houses relative to players
- **Difficulty**: Easier for seeker, good for casual play

### 5-10 Players  
- **Seeking Time**: 3 minutes (balanced)
- **Hiding Spots**: Moderate competition for houses
- **Difficulty**: Balanced challenge

### 11-20 Players
- **Seeking Time**: 3 minutes (challenging)
- **Hiding Spots**: High competition, strategy important
- **Difficulty**: Harder for seeker, exciting for large groups

## Updated Documentation
- **README.md**: Updated with player limits and timing
- **Game phases**: Clear explanation of new timings
- **Player management**: How AI filling/removing works

The game now supports the full range from intimate 2-player games to exciting 20-player party games, with intelligent management ensuring optimal experience at any scale!
