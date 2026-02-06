#!/bin/bash

# Simple SnapText - uses macOS screenshot tool + OCR

cd "$(dirname "$0")"

clear
echo "╔═══════════════════════════════════════════╗"
echo "║       SnapText - Quick OCR Mode          ║"
echo "╚═══════════════════════════════════════════╝"
echo ""
echo "📸 Instructions:"
echo "  1. Press SPACE or ENTER to start"
echo "  2. macOS screenshot tool will open"
echo "  3. Drag to select area"
echo "  4. OCR will run automatically"
echo ""
read -p "Press ENTER to start..." 

# Create temp file
TEMP_IMG="/tmp/snaptext_$(date +%s).png"

# Use macOS screencapture with interactive selection
echo "🎯 Select a region on your screen..."
screencapture -i -o "$TEMP_IMG"

if [ -f "$TEMP_IMG" ]; then
    echo "✅ Captured! Running OCR..."
    
    # Run our OCR on the captured image
    # We'll create a simple CLI mode for this
    ./target/release/snaptext --ocr-file "$TEMP_IMG"
    
    # Clean up
    rm "$TEMP_IMG"
else
    echo "❌ Capture cancelled"
fi

echo ""
echo "Press ENTER to exit..."
read
