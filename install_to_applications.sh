#!/bin/bash
clear
echo "╔══════════════════════════════════════════════════╗"
echo "║  Installing SnapText to Applications           ║"
echo "╚══════════════════════════════════════════════════╝"
echo ""
echo "This will:"
echo "  • Copy SnapText to /Applications/"
echo "  • Make it searchable via Spotlight"
echo "  • Available from Launchpad"
echo ""
read -p "Continue? (y/n) " -n 1 -r
echo ""

if [[ $REPLY =~ ^[Yy]$ ]]; then
    echo "📦 Installing..."
    
    # Copy the script
    sudo cp quick_ocr.sh /Applications/SnapText.command
    sudo chmod +x /Applications/SnapText.command
    
    # Copy the binary too for direct access
    sudo cp target/release/snaptext /Applications/SnapText
    
    echo ""
    echo "✅ Installation complete!"
    echo ""
    echo "🎯 How to use:"
    echo "  • Press Cmd+Space"
    echo "  • Type 'SnapText'"
    echo "  • Press Enter"
    echo "  • Select text and OCR!"
    echo ""
    echo "Or add to Dock:"
    echo "  • Open Finder → Applications"
    echo "  • Drag 'SnapText.command' to Dock"
    echo ""
else
    echo "Installation cancelled"
fi
