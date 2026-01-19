# Ray Tracer (rt)

A ray tracing renderer implemented in Rust that generates 3D scenes as PPM image files.

## Overview

This ray tracer implements the ray tracing algorithm to render 3D scenes. Instead of rasterizing shapes directly, the program:

1. **Shoots rays** from a virtual camera through each pixel
2. **Calculates intersections** with objects in the scene
3. **Computes lighting** including shadows, reflections, and refractions
4. **Outputs colors** to a PPM image file

### How Ray Tracing Works

For each pixel in the output image:
1. A ray is created from the camera position through that pixel
2. The ray is tested against all objects in the scene to find the nearest intersection
3. If an intersection is found:
   - The surface normal is calculated
   - Lighting is computed (ambient + diffuse + shadows)
   - Optional: Reflection and refraction are calculated recursively
4. The final color is written to the PPM file

## Features

### Mandatory Features

- ✅ **4 Geometric Objects**: Sphere, Cube, Plane, and Cylinder
- ✅ **Object Positioning**: All objects can be placed at any 3D coordinates
- ✅ **Camera Control**: Move and rotate the camera to view scenes from different angles
- ✅ **Lighting System**: Ambient light + point lights with brightness control
- ✅ **Shadows**: Objects cast shadows on other objects and surfaces
- ✅ **Configurable Resolution**: Easy to change output image dimensions

### Bonus Features

- ✅ **Reflection**: Reflective materials (mirror-like surfaces)
  - Use `--reflection` or `-r` flag to enable
  - See `REFLECTION_REFRACTION_GUIDE.md` for details
- ✅ **Refraction**: Transparent materials with index of refraction (glass effects)
  - Use `--refraction` or `-f` flag to enable
  - See `REFLECTION_REFRACTION_GUIDE.md` for details
- ⚠️ **Textures**: Framework ready (not fully implemented)
- ⚠️ **Particles**: Not implemented
- ⚠️ **Fluids**: Not implemented

## Installation

### Prerequisites

- Rust (latest stable version)
- Cargo (comes with Rust)

### Building

```bash
cargo build --release
```

## Usage

### Basic Usage

Render a scene and output to a PPM file:

```bash
cargo run --release > output.ppm
```

Or with specific options:

```bash
cargo run --release -- --width 800 --height 600 --scene 1 > scene1.ppm
```

### Command Line Arguments

```
Options:
  -w, --width <WIDTH>      Image width [default: 800]
  -h, --height <HEIGHT>    Image height [default: 600]
  -s, --scene <SCENE>      Scene number (1-5) [default: 1]
  -r, --reflection         Enable reflections
  -f, --refraction         Enable refractions
  -t, --textures           Enable textures (bonus)
```

### Scenes

The program includes 5 pre-built scenes:

- **Scene 1**: Single sphere with lighting
- **Scene 2**: Plane and cube with lower brightness
- **Scene 3**: All objects (sphere, cube, plane, cylinder)
- **Scene 4**: Same as scene 3, but from a different camera angle
- **Scene 5**: Bonus scene with reflective and refractive objects

### Examples

```bash
# Render scene 1 at default resolution (800x600)
cargo run --release -- --scene 1 > scene1.ppm

# Render scene 3 at lower resolution for testing
cargo run --release -- --scene 3 --width 400 --height 300 > test.ppm

# Render with reflections enabled (--reflection flag is REQUIRED)
cargo run --release -- --scene 5 --reflection > reflective.ppm

# Render with refractions enabled (--refraction flag is REQUIRED)
cargo run --release -- --scene 5 --refraction > glass.ppm

# Render with both reflections and refractions
cargo run --release -- --scene 5 --reflection --refraction > bonus.ppm
```

## Code Examples

### Creating Objects

#### Sphere

```rust
use rt::math::{Point3, Color};
use rt::ray::Material;

// Create a red sphere at position (0, 0, 0) with radius 1.0
scene.add_sphere(
    Point3::new(0.0, 0.0, 0.0),  // Center position
    1.0,                          // Radius
    Color::rgb(200.0, 100.0, 100.0),  // Color (R, G, B)
    Material::diffuse(Color::rgb(200.0, 100.0, 100.0)),
);
```

#### Cube

```rust
// Create a blue cube at position (2, 0, 0) with size 1.5
scene.add_cube(
    Point3::new(2.0, 0.0, 0.0),  // Center position
    1.5,                          // Size (edge length)
    Color::rgb(100.0, 150.0, 200.0),  // Color
    Material::diffuse(Color::rgb(100.0, 150.0, 200.0)),
);
```

#### Plane

```rust
// Create a grey floor plane at y = -2
scene.add_plane(
    Point3::new(0.0, -2.0, 0.0),  // Point on the plane
    Vec3::new(0.0, 1.0, 0.0),     // Normal vector (pointing up)
    Color::rgb(180.0, 180.0, 180.0),  // Color
    Material::diffuse(Color::rgb(180.0, 180.0, 180.0)),
);
```

#### Cylinder

```rust
// Create a green vertical cylinder
scene.add_cylinder(
    Point3::new(0.0, 0.0, 2.0),   // Center position
    Vec3::new(0.0, 1.0, 0.0),     // Axis direction (vertical)
    0.8,                          // Radius
    2.0,                          // Height
    Color::rgb(150.0, 200.0, 100.0),  // Color
    Material::diffuse(Color::rgb(150.0, 200.0, 100.0)),
);
```

### Changing Brightness

Brightness is controlled through:

1. **Light Intensity**: The intensity parameter of lights
2. **Ambient Light**: The ambient light level in the scene

```rust
// Add a light with specific intensity
scene.add_light(Light::white(
    Point3::new(3.0, 3.0, -3.0),  // Light position
    2.0                             // Intensity (higher = brighter)
));

// Set ambient light (background illumination)
scene.set_ambient_light(0.2);  // Range: 0.0 (dark) to 1.0 (bright)
```

**Example: Lower brightness scene**
```rust
// Lower intensity light
scene.add_light(Light::white(Point3::new(3.0, 3.0, -3.0), 0.8));
scene.set_ambient_light(0.15);  // Lower ambient light
```

### Moving the Camera

The camera is created with position, look-at point, and up vector:

```rust
use rt::camera::Camera;
use rt::math::{Point3, Vec3};

// Camera at position (0, 0, -5) looking at origin (0, 0, 0)
let camera = Camera::new(
    Point3::new(0.0, 0.0, -5.0),  // Camera position (look_from)
    Point3::new(0.0, 0.0, 0.0),   // Look at point (look_at)
    Vec3::new(0.0, 1.0, 0.0),     // Up vector
    90.0,                          // Field of view (degrees)
    4.0 / 3.0,                     // Aspect ratio (width/height)
);
```

**Example: Different camera angle**
```rust
// Camera moved to the right and up, looking at the same scene
let camera = Camera::new(
    Point3::new(5.0, 2.0, -5.0),  // New camera position
    Point3::new(0.0, 0.0, 0.0),   // Still looking at origin
    Vec3::new(0.0, 1.0, 0.0),     // Up vector
    90.0,
    4.0 / 3.0,
);
```

### Materials

#### Diffuse Material (Default)

```rust
Material::diffuse(Color::rgb(200.0, 100.0, 100.0))
```

#### Reflective Material

```rust
// 80% reflective mirror
Material::reflective(
    Color::rgb(200.0, 200.0, 200.0),  // Base color
    0.8                                 // Reflectivity (0.0 to 1.0)
)
```

#### Refractive Material (Glass)

```rust
// Glass with index of refraction 1.5
Material::refractive(
    Color::rgb(150.0, 200.0, 255.0),  // Base color
    1.5                                 // Index of refraction
)
```

## Project Structure

```
rt/
├── src/
│   ├── main.rs          # Entry point, CLI, scene definitions
│   ├── math.rs          # Vector3, Point3, Ray, Color math
│   ├── ray.rs           # Ray tracing core (HitRecord, Material, Hittable trait)
│   ├── objects.rs       # Sphere, Cube, Plane, Cylinder implementations
│   ├── camera.rs        # Camera with position and direction
│   ├── scene.rs         # Scene management (objects, lights)
│   ├── tracer.rs        # Main ray tracing algorithm
│   └── ppm.rs           # PPM file output
├── Cargo.toml           # Project dependencies
└── README.md            # This file
```

## How It Works

### Ray-Object Intersection

Each object implements the `Hittable` trait with a `hit()` method that:
1. Takes a ray and distance bounds (t_min, t_max)
2. Calculates if the ray intersects the object
3. Returns a `HitRecord` with intersection point, normal, and material

### Lighting Calculation

For each hit point:
1. **Ambient Light**: Base illumination from all directions
2. **Diffuse Lighting**: Lambertian shading based on surface normal and light direction
3. **Shadows**: Check if a ray from hit point to light is blocked
4. **Distance Attenuation**: Light intensity decreases with distance

### Shadow Calculation

```rust
// For each light:
1. Cast a ray from hit point toward light
2. Check if any object blocks this ray
3. If blocked, skip this light (shadow)
4. If not blocked, add diffuse contribution
```

### Reflection (Bonus)

When a ray hits a reflective surface:
1. Calculate the reflected direction using the surface normal
2. Recursively trace the reflected ray
3. Blend the original color with the reflected color based on reflectivity

### Refraction (Bonus)

When a ray hits a refractive surface:
1. Calculate the refracted direction using Snell's law
2. Handle total internal reflection
3. Recursively trace the refracted ray
4. Blend with the original color

## Output Format

The program outputs PPM (Portable PixMap) format files:

```
P3
800 600
255
255 0 0
0 255 0
...
```

- **P3**: ASCII PPM format
- **800 600**: Width and height
- **255**: Maximum color value
- Each subsequent line: R G B values (0-255)

### Viewing PPM Files

- **Linux/Mac**: Use `feh`, `gimp`, or `convert` (ImageMagick)
- **Windows**: Use image viewers that support PPM, or convert with ImageMagick
- **Online**: Upload to image converters

## Performance Tips

- **Testing**: Use lower resolutions (e.g., 400x300) during development
- **Final Render**: Use 800x600 for submission images
- **High Resolution**: 1200x1000 can take 30-40 minutes
- **Optimization**: The code uses basic optimizations; further improvements possible

## Required Images

The project must generate 4 specific images:

1. **scene1.ppm**: Single sphere with proper lighting
2. **scene2.ppm**: Plane and cube with lower brightness than scene1
3. **scene3.ppm**: All objects (sphere, cube, plane, cylinder)
4. **scene4.ppm**: Same as scene3, but from different camera position

Generate them with:

```bash
cargo run --release -- --scene 1 > scene1.ppm
cargo run --release -- --scene 2 > scene2.ppm
cargo run --release -- --scene 3 > scene3.ppm
cargo run --release -- --scene 4 > scene4.ppm
```

## Troubleshooting

### Image appears black
- Check that lights are added to the scene
- Verify camera is pointing at the scene
- Ensure objects are within the camera's field of view

### No shadows visible
- Verify light positions are correct
- Check that objects are positioned to cast shadows
- Ensure shadow ray calculation is working

### Objects not visible
- Check object positions relative to camera
- Verify camera field of view and aspect ratio
- Ensure objects are not behind the camera

### Compilation errors
- Ensure Rust is up to date: `rustup update`
- Clean and rebuild: `cargo clean && cargo build`

## Future Improvements

- [ ] Texture mapping for surfaces
- [ ] Particle system
- [ ] Fluid simulation
- [ ] Anti-aliasing (multisampling)
- [ ] Bounding volume hierarchy for faster rendering
- [ ] Parallel rendering (multithreading)

## License

This project is part of the 42/reboot01 curriculum.

## Author

Created as part of the rt (ray tracer) project at reboot01.


