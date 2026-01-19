# Quick Start Guide

## Building the Project

```bash
cargo build --release
```

## Generating Required Images

### Option 1: Use the Script (Recommended)

**Windows (PowerShell):**
```powershell
.\generate_images.ps1
```

**Linux/Mac:**
```bash
chmod +x generate_images.sh
./generate_images.sh
```

### Option 2: Manual Generation

Generate each of the 4 required images:

```bash
# Scene 1: Sphere
cargo run --release -- --scene 1 > scene1.ppm

# Scene 2: Plane + Cube (lower brightness)
cargo run --release -- --scene 2 > scene2.ppm

# Scene 3: All objects
cargo run --release -- --scene 3 > scene3.ppm

# Scene 4: All objects (different camera)
cargo run --release -- --scene 4 > scene4.ppm
```

## Testing at Lower Resolution

For faster testing during development:

```bash
cargo run --release -- --scene 1 --width 200 --height 150 > test.ppm
```

## Viewing PPM Files

- **Windows**: Use ImageMagick to convert: `magick scene1.ppm scene1.png`
- **Linux**: Use `feh`, `gimp`, or `convert` (ImageMagick)
- **Mac**: Use Preview or convert with ImageMagick
- **Online**: Upload to online PPM converters

## Bonus Features

### Reflections
```bash
cargo run --release -- --scene 5 --reflection > reflective.ppm
```

### Refractions (Glass)
```bash
cargo run --release -- --scene 5 --refraction > glass.ppm
```

### Both
```bash
cargo run --release -- --scene 5 --reflection --refraction > bonus.ppm
```

## Performance Notes

- **200x150**: ~5-10 seconds
- **400x300**: ~30-60 seconds  
- **800x600**: ~5-10 minutes
- **1200x1000**: ~30-40 minutes

Use lower resolutions for testing, then render final images at 800x600.

## Troubleshooting

**Image is black:**
- Check that lights are added to the scene
- Verify camera position and direction

**Objects not visible:**
- Ensure objects are in front of the camera
- Check field of view settings

**Compilation errors:**
- Run `rustup update` to ensure latest Rust
- Try `cargo clean && cargo build --release`

