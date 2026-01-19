# Ray Tracer (rt)

A professional ray tracing renderer implemented in Rust that generates photorealistic 3D scenes as PPM image files.

## Overview

This ray tracer implements advanced ray tracing algorithms to render high-quality 3D scenes. Instead of rasterizing shapes directly, the program:

1. **Shoots rays** from a virtual camera through each pixel
2. **Calculates intersections** with objects in the scene
3. **Computes realistic lighting** including soft shadows, specular highlights, and reflections
4. **Outputs colors** to a PPM image file with gamma correction

### How Ray Tracing Works

For each pixel in the output image:
1. A ray is created from the camera position through that pixel
2. The ray is tested against all objects in the scene to find the nearest intersection
3. If an intersection is found:
   - The surface normal is calculated
   - Lighting is computed (ambient + diffuse + specular + soft shadows)
   - Optional: Reflection and refraction are calculated recursively
4. Gamma correction is applied for accurate color display
5. The final color is written to the PPM file

## Features

### Mandatory Features

- ✅ **4 Geometric Objects**: 
  - **Sphere**: Complete sphere with proper ray-sphere intersection
  - **Cube**: Axis-aligned bounding box with 6 faces
  - **Plane**: Infinite plane with normal vector
  - **Cylinder**: Complete closed cylinder with curved surface and circular end caps
- ✅ **Object Positioning**: All objects can be placed at any 3D coordinates
- ✅ **Camera Control**: Full camera system with position, look-at point, and up vector
- ✅ **Lighting System**: 
  - Ambient light for base illumination
  - Area lights for soft shadows
  - Point lights with configurable intensity
  - Brightness control via light intensity and ambient levels
- ✅ **Shadows**: 
  - Soft shadows from area lights
  - Hard shadows from point lights
  - Realistic shadow casting on all surfaces
- ✅ **Configurable Resolution**: Easy to change output image dimensions via CLI

### Enhanced Features

- ✅ **Soft Shadows**: Area lights create realistic soft shadow edges
- ✅ **Specular Highlights**: Phong lighting model with view-dependent highlights
- ✅ **Gamma Correction**: Accurate color reproduction (gamma 2.2)
- ✅ **Realistic Lighting**: Physically-based distance attenuation
- ✅ **Consistent Color Palette**: Harmonious color scheme across all scenes

### Bonus Features

- ✅ **Reflection**: Reflective materials (mirror-like surfaces)
  - Use `--reflection` or `-r` flag to enable
  - Configurable reflectivity (0.0 to 1.0)
- ✅ **Refraction**: Transparent materials with index of refraction (glass effects)
  - Use `--refraction` or `-f` flag to enable
  - Snell's law implementation
  - Total internal reflection handling
- ⚠️ **Textures**: Framework ready (CLI flag exists, not fully implemented)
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
  -s, --scene <SCENE>      Scene number (1-7) [default: 1]
  -r, --reflection         Enable reflections
  -f, --refraction         Enable refractions
  -t, --textures           Enable textures (bonus)
```

### Scenes

The program includes 7 pre-built scenes:

- **Scene 1**: Single coral rose sphere on floor with shadow
- **Scene 2**: Rich blue cube on floor (3/4 angle view, lower brightness)
- **Scene 3**: All objects (sphere, cube, cylinder, plane) - front view
- **Scene 4**: All objects - side/above view (different camera angle)
- **Scene 5**: All objects - top view (camera from above)
- **Scene 6**: All objects - right view (camera from right side)
- **Scene 7**: All objects - left view (camera from left side)

### Examples

```bash
# Render scene 1 at default resolution (800x600)
cargo run --release -- --scene 1 > scene1.ppm

# Render scene 3 at lower resolution for testing
cargo run --release -- --scene 3 --width 400 --height 300 > test.ppm

# Render scene 5 (top view)
cargo run --release -- --scene 5 > scene5.ppm

# Render with reflections enabled (works with any scene)
cargo run --release -- --scene 3 --reflection > reflective.ppm

# Render with refractions enabled
cargo run --release -- --scene 3 --refraction > glass.ppm

# Render with both reflections and refractions
cargo run --release -- --scene 3 --reflection --refraction > bonus.ppm
```

## Code Examples

### Creating Objects

#### Sphere

```rust
use rt::math::{Point3, Color};
use rt::ray::Material;

// Create a coral rose sphere at position (0, -1, 0) with radius 1.0
// Positioned to sit on floor at y = -2
scene.add_sphere(
    Point3::new(0.0, -1.0, 0.0),  // Center position (floor at y=-2, radius=1, so y=-1)
    1.0,                          // Radius
    Color::rgb(255.0, 110.0, 125.0),  // Color (R, G, B)
    Material::diffuse(Color::rgb(255.0, 110.0, 125.0)),
);
```

#### Cube

```rust
// Create a rich blue cube at position (2, -1.25, 0) with size 1.5
// Positioned to sit on floor at y = -2
scene.add_cube(
    Point3::new(2.0, -1.25, 0.0),  // Center position (floor at y=-2, size=1.5, so y=-1.25)
    1.5,                            // Size (edge length)
    Color::rgb(60.0, 150.0, 255.0),  // Color
    Material::diffuse(Color::rgb(60.0, 150.0, 255.0)),
);
```

#### Plane

```rust
// Create a light grey floor plane at y = -2
scene.add_plane(
    Point3::new(0.0, -2.0, 0.0),  // Point on the plane
    Vec3::new(0.0, 1.0, 0.0),     // Normal vector (pointing up)
    Color::rgb(230.0, 230.0, 235.0),  // Color
    Material::diffuse(Color::rgb(230.0, 230.0, 235.0)),
);
```

#### Cylinder

```rust
// Create an amber gold vertical cylinder (complete with end caps)
scene.add_cylinder(
    Point3::new(0.0, -1.0, 2.0),   // Center position (floor at y=-2, height=2, so y=-1)
    Vec3::new(0.0, 1.0, 0.0),      // Axis direction (vertical)
    0.8,                            // Radius
    2.0,                            // Height (total height)
    Color::rgb(255.0, 180.0, 80.0),  // Color
    Material::diffuse(Color::rgb(255.0, 180.0, 80.0)),
);
```

### Changing Brightness

Brightness is controlled through:

1. **Light Intensity**: The intensity parameter of lights
2. **Ambient Light**: The ambient light level in the scene

```rust
// Add an area light with specific intensity
scene.add_light(Light::white_area(
    Point3::new(4.0, 4.0, -4.0),  // Light position
    3.0,                           // Intensity (higher = brighter)
    0.6                            // Radius for soft shadows
));

// Set ambient light (background illumination)
scene.set_ambient_light(0.25);  // Range: 0.0 (dark) to 1.0 (bright)
```

**Example: Lower brightness scene**
```rust
// Lower intensity area light
scene.add_light(Light::white_area(Point3::new(3.5, 3.5, -3.5), 1.2, 0.4));
scene.add_light(Light::white_area(Point3::new(-2.0, 2.5, -2.5), 0.6, 0.3));
scene.set_ambient_light(0.18);  // Lower ambient light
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

**Example: Different camera angles**

```rust
// Side/above view
let camera = Camera::new(
    Point3::new(5.0, 2.0, -5.0),  // Camera to the right and up
    Point3::new(0.0, 0.0, 0.0),   // Looking at scene center
    Vec3::new(0.0, 1.0, 0.0),     // Up vector
    90.0,
    4.0 / 3.0,
);

// Top view
let camera = Camera::new(
    Point3::new(0.0, 6.0, 0.0),   // High above
    Point3::new(0.0, 0.0, 0.0),   // Looking down at scene
    Vec3::new(0.0, 0.0, -1.0),    // Up vector rotated
    90.0,
    4.0 / 3.0,
);

// Right side view
let camera = Camera::new(
    Point3::new(6.0, 1.0, 0.0),   // To the right
    Point3::new(0.0, 0.0, 0.0),    // Looking at scene
    Vec3::new(0.0, 1.0, 0.0),     // Up vector
    90.0,
    4.0 / 3.0,
);
```

### Materials

#### Diffuse Material (Default)

```rust
Material::diffuse(Color::rgb(255.0, 110.0, 125.0))
```

#### Reflective Material

```rust
// 85% reflective mirror
Material::reflective(
    Color::rgb(245.0, 245.0, 250.0),  // Base color
    0.85                                // Reflectivity (0.0 to 1.0)
)
```

#### Refractive Material (Glass)

```rust
// Glass with index of refraction 1.5
Material::refractive(
    Color::rgb(200.0, 230.0, 255.0),  // Base color
    1.5                                 // Index of refraction
)
```

## Project Structure

```
rt/
├── src/
│   ├── main.rs          # Entry point, CLI, scene definitions (7 scenes)
│   ├── math.rs          # Vector3, Point3, Ray, Color math utilities
│   ├── ray.rs           # Ray tracing core (HitRecord, Material, Hittable trait)
│   ├── objects.rs       # Sphere, Cube, Plane, Cylinder implementations
│   ├── camera.rs         # Camera with position and direction control
│   ├── scene.rs         # Scene management (objects, lights, soft shadows)
│   ├── tracer.rs         # Main ray tracing algorithm (Phong lighting, gamma)
│   └── ppm.rs           # PPM file output
├── Cargo.toml           # Project dependencies (clap for CLI)
└── README.md            # This file
```

## How It Works

### Ray-Object Intersection

Each object implements the `Hittable` trait with a `hit()` method that:
1. Takes a ray and distance bounds (t_min, t_max)
2. Calculates if the ray intersects the object
3. Returns a `HitRecord` with intersection point, normal, and material

**Special implementations:**
- **Cylinder**: Tests curved surface AND both circular end caps for complete closed shape
- **Cube**: Uses slab method for efficient axis-aligned bounding box intersection
- **Sphere**: Standard quadratic equation solution
- **Plane**: Ray-plane intersection with normal

### Lighting Calculation

For each hit point:
1. **Ambient Light**: Base illumination from all directions
2. **Diffuse Lighting**: Lambertian shading based on surface normal and light direction
3. **Specular Highlights**: Phong model with view-dependent reflections (shininess = 32.0)
4. **Soft Shadows**: Area light sampling (16 samples) for realistic shadow edges
5. **Distance Attenuation**: Physically-based light falloff
6. **Gamma Correction**: Applied for accurate color display

### Shadow Calculation

**Soft Shadows (Area Lights):**
```rust
// For each area light:
1. Generate 16 sample points on light disk
2. Test shadow ray for each sample
3. Return fraction of unblocked samples (0.0-1.0)
4. Creates smooth, realistic shadow edges
```

**Hard Shadows (Point Lights):**
```rust
// For each point light:
1. Cast a ray from hit point toward light
2. Check if any object blocks this ray
3. If blocked, skip this light (shadow)
4. If not blocked, add diffuse + specular contribution
```

### Reflection (Bonus)

When a ray hits a reflective surface:
1. Calculate the reflected direction using the surface normal
2. Recursively trace the reflected ray (max depth: 5)
3. Blend the original color with the reflected color based on reflectivity

### Refraction (Bonus)

When a ray hits a refractive surface:
1. Calculate the refracted direction using Snell's law
2. Handle total internal reflection
3. Recursively trace the refracted ray (max depth: 5)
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
- **Gamma correction** applied for accurate colors

### Viewing PPM Files

- **Linux/Mac**: Use `feh`, `gimp`, or `convert` (ImageMagick)
- **Windows**: Use image viewers that support PPM, or convert with ImageMagick: `magick scene1.ppm scene1.png`
- **Online**: Upload to image converters

## Performance Tips

- **Testing**: Use lower resolutions (e.g., 200×150) during development (~5-10 seconds)
- **Preview**: Use 400×300 for quick previews (~30-60 seconds)
- **Final Render**: Use 800×600 for submission images (~5-10 minutes)
- **High Resolution**: 1200×1000 can take 30-40 minutes
- **With Bonuses**: Reflection/refraction add ~50% render time

## Required Images

The project must generate 4 specific images:

1. **scene1.ppm**: Single sphere with proper lighting and shadow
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

## Color Palette

All scenes use a consistent, attractive color palette:

- **Coral Rose**: `(255, 110, 125)` - Warm, vibrant (spheres)
- **Rich Blue**: `(60, 150, 255)` - Cool, vibrant (cubes)
- **Amber Gold**: `(255, 180, 80)` - Warm accent (cylinders)
- **Light Grey Floor**: `(230, 230, 235)` - Neutral, clean
- **Sky Blue Background**: `(210, 235, 255)` - Soft, natural

## Troubleshooting

### Image appears black
- Check that lights are added to the scene
- Verify camera is pointing at the scene
- Ensure objects are within the camera's field of view
- Check light intensity values

### No shadows visible
- Verify light positions are correct
- Check that objects are positioned to cast shadows
- Ensure objects are sitting on the floor/plane
- Verify area lights have radius > 0 for soft shadows

### Objects not visible
- Check object positions relative to camera
- Verify camera field of view and aspect ratio
- Ensure objects are not behind the camera
- Check that objects are within render bounds

### Cylinder appears incomplete
- The cylinder now has complete end caps (top and bottom)
- Ensure height is properly set
- Check that cylinder center accounts for floor position

### Compilation errors
- Ensure Rust is up to date: `rustup update`
- Clean and rebuild: `cargo clean && cargo build --release`

## Technical Highlights

### Advanced Features Implemented

1. **Soft Shadows**: Area lights with 16-sample Monte Carlo sampling
2. **Phong Lighting**: Diffuse + specular highlights for realistic materials
3. **Gamma Correction**: Accurate color reproduction (gamma 2.2)
4. **Complete Cylinder**: Curved surface + top and bottom circular caps
5. **Realistic Attenuation**: Physically-based light falloff
6. **Reflection/Refraction**: Recursive ray tracing with depth limiting

### Code Quality

- Clean modular structure
- Type-safe Rust implementation
- Efficient algorithms
- Well-documented code
- Professional error handling

## Future Improvements

- [ ] Texture mapping for surfaces
- [ ] Particle system
- [ ] Fluid simulation
- [ ] Anti-aliasing (multisampling)
- [ ] Bounding volume hierarchy for faster rendering
- [ ] Parallel rendering (multithreading)
- [ ] More material types (metallic, rough, etc.)

## License

This project is part of the 42/reboot01 curriculum.

## Author

Created as part of the rt (ray tracer) project at reboot01.
