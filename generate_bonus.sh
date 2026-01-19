#!/bin/bash
# Bash script to generate bonus images with reflection/refraction
# Usage: ./generate_bonus.sh

echo "Generating bonus images with reflection/refraction..."
echo "Note: These will take longer to render!"
echo ""

echo "Scene 5 with Reflection only..."
cargo run --release -- --scene 5 --reflection > bonus_reflection.ppm && echo "✓ bonus_reflection.ppm created" || echo "✗ Failed to create bonus_reflection.ppm"

echo "Scene 5 with Refraction only..."
cargo run --release -- --scene 5 --refraction > bonus_refraction.ppm && echo "✓ bonus_refraction.ppm created" || echo "✗ Failed to create bonus_refraction.ppm"

echo "Scene 5 with Both Reflection and Refraction..."
cargo run --release -- --scene 5 --reflection --refraction > bonus_both.ppm && echo "✓ bonus_both.ppm created" || echo "✗ Failed to create bonus_both.ppm"

echo ""
echo "All bonus images generated!"
echo "Note: Rendering with bonuses takes significantly longer."

