#!/bin/bash
# Bash script to demonstrate resolution control
# Usage: ./demo_resolution.sh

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

