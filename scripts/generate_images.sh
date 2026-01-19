#!/bin/bash
# Bash script to generate all 4 required images
# Usage: ./generate_images.sh


echo "Generating required images..."

echo "Scene 1: Sphere..."
cargo run --release -- --scene 1 > scene1.ppm && echo "✓ scene1.ppm created" || echo "✗ Failed to create scene1.ppm"

echo "Scene 2: Plane + Cube (lower brightness)..."
cargo run --release -- --scene 2 > scene2.ppm && echo "✓ scene2.ppm created" || echo "✗ Failed to create scene2.ppm"

echo "Scene 3: All objects..."
cargo run --release -- --scene 3 > scene3.ppm && echo "✓ scene3.ppm created" || echo "✗ Failed to create scene3.ppm"

echo "Scene 4: All objects (different camera)..."
cargo run --release -- --scene 4 > scene4.ppm && echo "✓ scene4.ppm created" || echo "✗ Failed to create scene4.ppm"

# Scene 5 - Top view
cargo run --release -- --scene 5 > scene5.ppm

# Scene 6 - Right view
cargo run --release -- --scene 6 > scene6.ppm

# Scene 7 - Left view
cargo run --release -- --scene 7 > scene7.ppm

# Scene 8 - Bonus (reflection/refraction)
cargo run --release -- --scene 8 --reflection --refraction > scene8.ppm

echo ""
echo "All images generated!"
echo "Note: Rendering can take several minutes per image at 800x600 resolution."




echo "Demonstrating Camera Movement"
echo "============================"
echo ""

echo "Scene 3: Front view camera"
echo "  Camera position: (0, 0, -5) - directly in front"
echo "  Rendering..."
cargo run --release -- --scene 3 --width 400 --height 300 > demo_scene3.ppm
echo "  ✓ Created: demo_scene3.ppm"

echo ""
echo "Scene 4: Side/above view camera"
echo "  Camera position: (5, 2, -5) - to the right and up"
echo "  Rendering..."
cargo run --release -- --scene 4 --width 400 --height 300 > demo_scene4.ppm
echo "  ✓ Created: demo_scene4.ppm"

echo ""
echo "Comparison:"
echo "  - Same objects: Sphere, Cube, Cylinder, Plane"
echo "  - Same positions: Identical coordinates"
echo "  - Same colors: Identical RGB values"
echo "  - Different camera: Different viewing angle"
echo ""
echo "The images show the SAME scene from DIFFERENT perspectives!"
echo ""
echo "Check the code in src/main.rs:"
echo "  - create_scene_3(): Camera at (0, 0, -5)"
echo "  - create_scene_4(): Camera at (5, 2, -5)"
echo "  - Objects are identical in both scenes"

echo "Demonstrating Resolution Control"
echo "================================"
echo ""

echo "1. Default resolution (800x600):"
START=$(date +%s)
cargo run --release -- --scene 1 --width 800 --height 600 > demo_default.ppm
END=$(date +%s)
DURATION=$((END - START))
echo "   Created: demo_default.ppm (800×600) - Took ${DURATION} seconds"

echo ""
echo "2. Reduced resolution (200x150):"
START=$(date +%s)
cargo run --release -- --scene 1 --width 200 --height 150 > demo_reduced.ppm
END=$(date +%s)
DURATION=$((END - START))
echo "   Created: demo_reduced.ppm (200×150) - Took ${DURATION} seconds"

echo ""
echo "3. Custom resolution (400x300):"
START=$(date +%s)
cargo run --release -- --scene 1 --width 400 --height 300 > demo_custom.ppm
END=$(date +%s)
DURATION=$((END - START))
echo "   Created: demo_custom.ppm (400×300) - Took ${DURATION} seconds"

echo ""
echo "File Sizes:"
if [ -f "demo_default.ppm" ]; then
    SIZE=$(du -h demo_default.ppm | cut -f1)
    echo "   demo_default.ppm: ${SIZE}"
fi
if [ -f "demo_reduced.ppm" ]; then
    SIZE=$(du -h demo_reduced.ppm | cut -f1)
    echo "   demo_reduced.ppm: ${SIZE}"
fi
if [ -f "demo_custom.ppm" ]; then
    SIZE=$(du -h demo_custom.ppm | cut -f1)
    echo "   demo_custom.ppm: ${SIZE}"
fi

echo ""
echo "Done! Notice how lower resolution renders much faster."
echo "You can use --width and --height to change resolution easily."

