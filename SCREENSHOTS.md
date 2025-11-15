# Adding Screenshots to README

To make your repository more visually appealing, add screenshots of the running simulation.

## Quick Method

1. Run your simulation: `cargo run --release`
2. Take screenshots showing:
   - Tank at different levels
   - Pumps in different states
   - The setpoint controls being adjusted
3. Save them in a `screenshots/` or `docs/` folder
4. Add to README.md after the title section:

```markdown
## Screenshots

![Pumping Station HMI - Running State](screenshots/running_state.png)
*Tank level rising with Pump 1 active*

![Setpoint Adjustment](screenshots/setpoint_control.png)
*Configurable start/stop setpoints with visual indicators*
```

## Alternative: Animated GIF

For maximum impact, create an animated GIF showing the simulation in action:

**On Linux:**
```bash
# Using byzanz (install: sudo apt-get install byzanz)
byzanz-record --duration=15 --x=200 --y=200 --width=800 --height=600 demo.gif

# Or using peek (GUI tool)
sudo apt-get install peek
peek  # Then use the GUI to record
```

**On macOS:**
Use QuickTime Player to record screen, then convert to GIF:
```bash
# Install ffmpeg: brew install ffmpeg
ffmpeg -i recording.mov -vf "fps=10,scale=800:-1:flags=lanczos" demo.gif
```

**On Windows:**
- Use ScreenToGif (free tool)
- Or ShareX with GIF recording

Then add to README:
```markdown
## Demo

![Pumping Station Simulation](demo.gif)
```

## Suggested Screenshots

1. **idle_state.png** - Tank at mid-level, both pumps grey
2. **running_state.png** - Tank filling/draining, one pump green
3. **setpoints.png** - Close-up of the parameter adjustment box
4. **alternation.png** - Show pump alternation (take two screenshots, Pump 1 then Pump 2)
5. **fault_state.png** - System in fault condition (press 'E' key)

Add these to the README right after the badge section for immediate visual impact.
