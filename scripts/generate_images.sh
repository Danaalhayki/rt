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

echo ""
echo "All images generated!"
echo "Note: Rendering can take several minutes per image at 800x600 resolution."


