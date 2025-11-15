#!/bin/bash

# Setup script for Pumping Station HMI repository

set -e

PROJECT_DIR=~/Desktop/ferrous_systems/embedded_rust/pumping-station-hmi
GITHUB_USER="ghaworth"
REPO_NAME="pumping-station-hmi"

echo "=== Pumping Station HMI - GitHub Repository Setup ==="
echo ""

# Check if we're in the right directory
if [ ! -f "Cargo.toml" ]; then
    echo "Error: Cargo.toml not found. Please run this script from the project directory:"
    echo "  cd $PROJECT_DIR"
    echo "  bash setup_git.sh"
    exit 1
fi

echo "1. Initialising git repository..."
if [ ! -d ".git" ]; then
    git init
    echo "   ✓ Git repository initialised"
else
    echo "   ✓ Git repository already exists"
fi

echo ""
echo "2. Adding files to git..."
git add .
echo "   ✓ Files staged"

echo ""
echo "3. Creating initial commit..."
if git rev-parse HEAD >/dev/null 2>&1; then
    echo "   ✓ Commits already exist, skipping initial commit"
else
    git commit -m "Initial commit: Dual-pump pumping station HMI simulation

- Implements hysteresis control with configurable setpoints
- Pump alternation for wear balancing
- Three-state machine (Idle, Running, Fault)
- Interactive Nannou-based HMI with tank mimic
- Real-time flow simulation with adjustable parameters"
    echo "   ✓ Initial commit created"
fi

echo ""
echo "4. Setting up GitHub remote..."
git remote remove origin 2>/dev/null || true
git remote add origin "https://github.com/$GITHUB_USER/$REPO_NAME.git"
echo "   ✓ Remote 'origin' configured"

echo ""
echo "5. Renaming branch to main (if necessary)..."
current_branch=$(git rev-parse --abbrev-ref HEAD)
if [ "$current_branch" != "main" ]; then
    git branch -M main
    echo "   ✓ Branch renamed to 'main'"
else
    echo "   ✓ Already on 'main' branch"
fi

echo ""
echo "=== Setup Complete ==="
echo ""
echo "Next steps:"
echo ""
echo "1. Create the repository on GitHub:"
echo "   → Go to: https://github.com/new"
echo "   → Repository name: $REPO_NAME"
echo "   → Description: Dual-pump pumping station HMI simulation in Rust"
echo "   → Make it public"
echo "   → DON'T initialize with README, .gitignore, or license (we have those)"
echo ""
echo "2. Push to GitHub:"
echo "   → Run: git push -u origin main"
echo ""
echo "3. (Optional) Add topics to the repository:"
echo "   → rust, embedded-systems, nannou, simulation, control-systems, scada"
echo ""
