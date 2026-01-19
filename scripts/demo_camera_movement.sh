#!/bin/bash
# Bash script to demonstrate camera movement
# Usage: ./demo_camera_movement.sh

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

