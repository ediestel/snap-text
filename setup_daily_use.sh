#!/bin/bash
clear
echo "╔══════════════════════════════════════════════════╗"
echo "║  SnapText - Daily Usage Setup                   ║"
echo "╚══════════════════════════════════════════════════╝"
echo ""
echo "Choose your preferred setup:"
echo ""
echo "1) Copy to Applications folder"
echo "   → Access from Launchpad/Spotlight"
echo ""
echo "2) Create Desktop shortcut"
echo "   → Quick access from desktop"
echo ""
echo "3) Create Dock launcher"
echo "   → Instructions to add to Dock"
echo ""
echo "4) Show quick usage guide"
echo "   → How to use it anytime"
echo ""
read -p "Enter choice (1-4): " choice

case $choice in
    1)
        echo ""
        echo "📦 Installing to Applications..."
        sudo cp quick_ocr.sh /Applications/SnapText.command
        sudo chmod +x /Applications/SnapText.command
        echo "✅ Done! Search 'SnapText' in Spotlight"
        ;;
    2)
        echo ""
        echo "🖥️  Creating Desktop shortcut..."
        cp quick_ocr.sh ~/Desktop/SnapText.command
        echo "✅ Done! 'SnapText.command' is on your Desktop"
        ;;
    3)
        echo ""
        echo "📌 To add to Dock:"
        echo "1. Drag 'quick_ocr.sh' to your Dock"
        echo "2. It will stay there for quick access"
        echo "3. Click it anytime to capture + OCR"
        ;;
    4)
        echo ""
        echo "📖 Quick Usage Guide:"
        echo ""
        echo "To use SnapText anytime:"
        echo "1. Run: ./quick_ocr.sh"
        echo "2. Press ENTER"
        echo "3. Drag to select text on screen"
        echo "4. Text appears + copied to clipboard"
        echo ""
        echo "Tip: Bookmark this location in Finder!"
        ;;
    *)
        echo "Invalid choice"
        ;;
esac

echo ""
echo "Press ENTER to continue..."
read
