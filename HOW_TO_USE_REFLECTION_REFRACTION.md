# How to Use Reflection and Refraction

## Quick Commands

### Reflection Only
```bash
cargo run --release -- --scene 5 --reflection > reflective.ppm
```

### Refraction Only  
```bash
cargo run --release -- --scene 5 --refraction > glass.ppm
```

### Both Together
```bash
cargo run --release -- --scene 5 --reflection --refraction > bonus.ppm
```

### Using Short Flags
```bash
# Reflection with short flag
cargo run --release -- --scene 5 -r > reflective.ppm

# Refraction with short flag
cargo run --release -- --scene 5 -f > glass.ppm

# Both with short flags
cargo run --release -- --scene 5 -r -f > bonus.ppm
```

## Important Notes

1. **Flags are REQUIRED**: Even though Scene 5 has reflective and refractive objects, you MUST use the `--reflection` and/or `--refraction` flags for them to work.

2. **Performance**: Reflection and refraction use recursive ray tracing, so rendering takes longer:
   - Without bonuses: ~5-10 minutes (800x600)
   - With reflection: ~10-15 minutes
   - With refraction: ~15-20 minutes  
   - With both: ~20-30 minutes

3. **Testing**: Use lower resolution for faster testing:
   ```bash
   cargo run --release -- --scene 5 --reflection --refraction --width 400 --height 300 > test.ppm
   ```

## Using Helper Scripts

### Windows (PowerShell)
```powershell
.\generate_bonus.ps1
```

### Linux/Mac
```bash
chmod +x generate_bonus.sh
./generate_bonus.sh
```

This will generate:
- `bonus_reflection.ppm` - Reflection only
- `bonus_refraction.ppm` - Refraction only
- `bonus_both.ppm` - Both features

## Scene 5 Contents

Scene 5 includes:
- **Reflective sphere** (left) - Mirror-like surface
- **Refractive sphere** (right) - Glass-like transparent surface
- **Regular cube** (back) - Standard material
- **Plane** (floor) - Grey ground

## Creating Custom Reflective/Refractive Objects

See `REFLECTION_REFRACTION_GUIDE.md` for detailed code examples on how to create your own reflective and refractive objects in custom scenes.

