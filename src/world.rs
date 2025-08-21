use bevy::prelude::*;
use rand::Rng;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, (
                setup_world,
                spawn_streets,
                spawn_houses,
            ).chain());
    }
}

#[derive(Component)]
pub struct Street;

#[derive(Component)]
pub struct House {
    pub can_hide: bool,
}

#[derive(Component)]
pub struct WorldBoundary;

fn setup_world(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    // Create world boundaries as 3D walls
    let boundary_thickness = 2.0;
    let boundary_height = 5.0;
    let world_size = 100.0;
    
    let wall_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.3, 0.3, 0.3),
        ..default()
    });
    
    let wall_mesh = meshes.add(Cuboid::new(1.0, boundary_height, 1.0));
    
    // Top boundary
    commands.spawn((
        Mesh3d(wall_mesh.clone()),
        MeshMaterial3d(wall_material.clone()),
        Transform::from_translation(Vec3::new(0.0, boundary_height / 2.0, world_size / 2.0 + boundary_thickness / 2.0))
            .with_scale(Vec3::new(world_size + boundary_thickness * 2.0, 1.0, boundary_thickness)),
        WorldBoundary,
    ));
    
    // Bottom boundary
    commands.spawn((
        Mesh3d(wall_mesh.clone()),
        MeshMaterial3d(wall_material.clone()),
        Transform::from_translation(Vec3::new(0.0, boundary_height / 2.0, -world_size / 2.0 - boundary_thickness / 2.0))
            .with_scale(Vec3::new(world_size + boundary_thickness * 2.0, 1.0, boundary_thickness)),
        WorldBoundary,
    ));
    
    // Left boundary
    commands.spawn((
        Mesh3d(wall_mesh.clone()),
        MeshMaterial3d(wall_material.clone()),
        Transform::from_translation(Vec3::new(-world_size / 2.0 - boundary_thickness / 2.0, boundary_height / 2.0, 0.0))
            .with_scale(Vec3::new(boundary_thickness, 1.0, world_size)),
        WorldBoundary,
    ));
    
    // Right boundary
    commands.spawn((
        Mesh3d(wall_mesh.clone()),
        MeshMaterial3d(wall_material.clone()),
        Transform::from_translation(Vec3::new(world_size / 2.0 + boundary_thickness / 2.0, boundary_height / 2.0, 0.0))
            .with_scale(Vec3::new(boundary_thickness, 1.0, world_size)),
        WorldBoundary,
    ));
    
    // Add ground plane
    let ground_mesh = meshes.add(Plane3d::default().mesh().size(world_size, world_size));
    let ground_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.2, 0.7, 0.2),
        ..default()
    });
    
    commands.spawn((
        Mesh3d(ground_mesh),
        MeshMaterial3d(ground_material),
        Transform::from_translation(Vec3::new(0.0, 0.0, 0.0)),
    ));
}

fn spawn_streets(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let street_width = 8.0;
    let world_size = 100.0;
    
    let street_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.4, 0.4, 0.4),
        ..default()
    });
    
    let street_mesh = meshes.add(Cuboid::new(1.0, 0.1, 1.0));
    
    // Horizontal streets
    for i in 0..4 {
        let z = -world_size / 2.0 + (i as f32 + 1.0) * world_size / 5.0;
        commands.spawn((
            Mesh3d(street_mesh.clone()),
            MeshMaterial3d(street_material.clone()),
            Transform::from_translation(Vec3::new(0.0, 0.05, z))
                .with_scale(Vec3::new(world_size, 1.0, street_width)),
            Street,
        ));
    }
    
    // Vertical streets
    for i in 0..4 {
        let x = -world_size / 2.0 + (i as f32 + 1.0) * world_size / 5.0;
        commands.spawn((
            Mesh3d(street_mesh.clone()),
            MeshMaterial3d(street_material.clone()),
            Transform::from_translation(Vec3::new(x, 0.05, 0.0))
                .with_scale(Vec3::new(street_width, 1.0, world_size)),
            Street,
        ));
    }
}

fn spawn_houses(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let mut rng = rand::thread_rng();
    let world_size = 90.0; // Slightly smaller to keep houses within boundaries
    
    // Create a grid of potential house positions
    let houses_per_row = 8;
    let houses_per_col = 8;
    let spacing_x = world_size / houses_per_row as f32;
    let spacing_z = world_size / houses_per_col as f32;
    
    let house_mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let roof_mesh = meshes.add(Cuboid::new(1.0, 0.3, 1.0));
    let door_mesh = meshes.add(Cuboid::new(0.2, 0.8, 0.05));
    
    for row in 0..houses_per_row {
        for col in 0..houses_per_col {
            // Don't place houses on every grid position (create variety)
            if rng.gen_bool(0.7) { // 70% chance to place a house
                let x = -world_size / 2.0 + (row as f32 + 0.5) * spacing_x;
                let z = -world_size / 2.0 + (col as f32 + 0.5) * spacing_z;
                
                // Avoid placing houses too close to the center (spawn area)
                if x.abs() > 10.0 || z.abs() > 10.0 {
                    let house_width = rng.gen_range(4.0..8.0);
                    let house_height = rng.gen_range(4.0..7.0);
                    let house_depth = rng.gen_range(4.0..8.0);
                    
                    let house_color = match rng.gen_range(0..4) {
                        0 => Color::srgb(0.8, 0.6, 0.4), // Brown
                        1 => Color::srgb(0.7, 0.7, 0.8), // Light gray
                        2 => Color::srgb(0.6, 0.8, 0.6), // Light green
                        _ => Color::srgb(0.8, 0.7, 0.6), // Beige
                    };
                    
                    let house_material = materials.add(StandardMaterial {
                        base_color: house_color,
                        ..default()
                    });
                    
                    // Main house structure
                    commands.spawn((
                        Mesh3d(house_mesh.clone()),
                        MeshMaterial3d(house_material.clone()),
                        Transform::from_translation(Vec3::new(x, house_height / 2.0, z))
                            .with_scale(Vec3::new(house_width, house_height, house_depth)),
                        House { can_hide: true },
                    ));
                    
                    // Add a roof
                    let roof_material = materials.add(StandardMaterial {
                        base_color: Color::srgb(0.5, 0.3, 0.2),
                        ..default()
                    });
                    
                    commands.spawn((
                        Mesh3d(roof_mesh.clone()),
                        MeshMaterial3d(roof_material),
                        Transform::from_translation(Vec3::new(x, house_height + 0.5, z))
                            .with_scale(Vec3::new(house_width + 1.0, 1.0, house_depth + 1.0)),
                    ));
                    
                    // Add a door
                    let door_material = materials.add(StandardMaterial {
                        base_color: Color::srgb(0.3, 0.2, 0.1),
                        ..default()
                    });
                    
                    commands.spawn((
                        Mesh3d(door_mesh.clone()),
                        MeshMaterial3d(door_material),
                        Transform::from_translation(Vec3::new(x, 1.0, z + house_depth / 2.0 + 0.1)),
                    ));
                }
            }
        }
    }
    
    // Add some decorative elements
    spawn_trees(&mut commands, &mut meshes, &mut materials, &mut rng, world_size);
    spawn_street_lamps(&mut commands, &mut meshes, &mut materials, world_size);
}

fn spawn_trees(commands: &mut Commands, meshes: &mut ResMut<Assets<Mesh>>, materials: &mut ResMut<Assets<StandardMaterial>>, rng: &mut impl rand::Rng, world_size: f32) {
    let trunk_mesh = meshes.add(Cylinder::new(0.5, 4.0));
    let leaves_mesh = meshes.add(Sphere::new(2.5));
    
    let trunk_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.4, 0.2, 0.1),
        ..default()
    });
    
    let leaves_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.2, 0.6, 0.2),
        ..default()
    });
    
    for _ in 0..30 {
        let x = rng.gen_range(-world_size / 2.0..world_size / 2.0);
        let z = rng.gen_range(-world_size / 2.0..world_size / 2.0);
        
        // Tree trunk
        commands.spawn((
            Mesh3d(trunk_mesh.clone()),
            MeshMaterial3d(trunk_material.clone()),
            Transform::from_translation(Vec3::new(x, 2.0, z)),
        ));
        
        // Tree leaves
        commands.spawn((
            Mesh3d(leaves_mesh.clone()),
            MeshMaterial3d(leaves_material.clone()),
            Transform::from_translation(Vec3::new(x, 5.5, z)),
        ));
    }
}

fn spawn_street_lamps(commands: &mut Commands, meshes: &mut ResMut<Assets<Mesh>>, materials: &mut ResMut<Assets<StandardMaterial>>, world_size: f32) {
    let lamp_spacing = 15.0;
    let lamp_count = (world_size / lamp_spacing) as i32;
    
    let post_mesh = meshes.add(Cylinder::new(0.2, 8.0));
    let light_mesh = meshes.add(Sphere::new(0.8));
    
    let post_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.3, 0.3, 0.3),
        ..default()
    });
    
    let light_material = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 1.0, 0.8),
        emissive: LinearRgba::rgb(1.0, 1.0, 0.8).into(),
        ..default()
    });
    
    for i in 0..lamp_count {
        for j in 0..lamp_count {
            let x = -world_size / 2.0 + i as f32 * lamp_spacing;
            let z = -world_size / 2.0 + j as f32 * lamp_spacing;
            
            // Lamp post
            commands.spawn((
                Mesh3d(post_mesh.clone()),
                MeshMaterial3d(post_material.clone()),
                Transform::from_translation(Vec3::new(x, 4.0, z)),
            ));
            
            // Lamp light
            commands.spawn((
                Mesh3d(light_mesh.clone()),
                MeshMaterial3d(light_material.clone()),
                Transform::from_translation(Vec3::new(x, 7.5, z)),
            ));
        }
    }
}
