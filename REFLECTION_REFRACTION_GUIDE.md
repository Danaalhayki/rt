# Reflection and Refraction Guide

## Quick Start

### Render with Reflection Only
```bash
cargo run --release -- --scene 5 --reflection > reflective.ppm
```

### Render with Refraction Only
```bash
cargo run --release -- --scene 5 --refraction > glass.ppm
```

### Render with Both Reflection and Refraction
```bash
cargo run --release -- --scene 5 --reflection --refraction > bonus.ppm
```

## Understanding the Flags

- `--reflection` or `-r`: Enables reflection calculations (mirror-like surfaces)
- `--refraction` or `-f`: Enables refraction calculations (glass-like surfaces)

**Important**: These flags must be enabled for reflection/refraction to work, even if objects have reflective/refractive materials!

## Scene 5 - Bonus Scene

Scene 5 includes:
- **Reflective sphere** (left): Mirror-like surface
- **Refractive sphere** (right): Glass-like transparent surface
- **Regular cube** (back): Standard diffuse material
- **Plane** (floor): Grey ground plane

## Creating Your Own Reflective/Refractive Objects

### Reflective Material (Mirror)

```rust
// 80% reflective mirror
Material::reflective(
    Color::rgb(200.0, 200.0, 200.0),  // Base color
    0.8                                 // Reflectivity (0.0 to 1.0)
)

// Example: Add a reflective sphere
scene.add_sphere(
    Point3::new(0.0, 0.0, 0.0),
    1.0,
    Color::rgb(255.0, 255.0, 255.0),
    Material::reflective(Color::rgb(255.0, 255.0, 255.0), 0.9),
);
```

### Refractive Material (Glass)

```rust
// Glass with index of refraction 1.5 (typical glass)
Material::refractive(
    Color::rgb(150.0, 200.0, 255.0),  // Base color (slight blue tint)
    1.5                                 // Index of refraction
)

// Example: Add a glass sphere
scene.add_sphere(
    Point3::new(2.0, 0.0, 0.0),
    1.0,
    Color::rgb(200.0, 220.0, 255.0),
    Material::refractive(Color::rgb(200.0, 220.0, 255.0), 1.5),
);
```

### Common Index of Refraction Values

- **Air**: 1.0
- **Water**: 1.33
- **Glass**: 1.5
- **Diamond**: 2.4

## Performance Note

Reflection and refraction use recursive ray tracing, which can significantly increase render time:
- **Without bonuses**: ~5-10 minutes for 800x600
- **With reflection**: ~10-15 minutes
- **With refraction**: ~15-20 minutes
- **With both**: ~20-30 minutes

For testing, use lower resolution:
```bash
cargo run --release -- --scene 5 --reflection --refraction --width 400 --height 300 > test_bonus.ppm
```

## Tips for Best Results

1. **Reflective surfaces work best with:**
   - Other objects nearby to reflect
   - Good lighting to show reflections
   - Contrasting colors in the scene

2. **Refractive surfaces work best with:**
   - Objects behind them (to show distortion)
   - Multiple light sources
   - Different colored objects to show color filtering

3. **Combining both:**
   - Place reflective and refractive objects near each other
   - They will reflect/refract each other for interesting effects

## Example: Custom Scene with Reflection/Refraction

You can modify `src/main.rs` to create custom scenes. Here's an example:

```rust
fn create_custom_bonus_scene() -> (Scene, Camera) {
    let mut scene = Scene::new();
    
    // Floor
    scene.add_plane(
        Point3::new(0.0, -2.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Color::rgb(100.0, 100.0, 100.0),
        Material::diffuse(Color::rgb(100.0, 100.0, 100.0)),
    );

    // Reflective cube (mirror)
    scene.add_cube(
        Point3::new(-2.0, 0.0, 0.0),
        1.5,
        Color::rgb(255.0, 255.0, 255.0),
        Material::reflective(Color::rgb(255.0, 255.0, 255.0), 0.9),
    );

    // Glass sphere
    scene.add_sphere(
        Point3::new(2.0, 0.0, 0.0),
        1.0,
        Color::rgb(200.0, 220.0, 255.0),
        Material::refractive(Color::rgb(200.0, 220.0, 255.0), 1.5),
    );

    // Regular object to be reflected/refracted
    scene.add_sphere(
        Point3::new(0.0, 2.0, 2.0),
        0.8,
        Color::rgb(255.0, 100.0, 100.0),
        Material::diffuse(Color::rgb(255.0, 100.0, 100.0)),
    );

    // Lights
    scene.add_light(Light::white(Point3::new(3.0, 3.0, -3.0), 2.0));
    scene.add_light(Light::white(Point3::new(-3.0, 3.0, -3.0), 1.5));
    scene.set_ambient_light(0.15);

    let camera = Camera::new(
        Point3::new(0.0, 0.0, -5.0),
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        90.0,
        4.0 / 3.0,
    );

    (scene, camera)
}
```

Then render with:
```bash
cargo run --release -- --scene 5 --reflection --refraction > custom_bonus.ppm
```

