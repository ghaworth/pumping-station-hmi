# Quick Setup Guide

Follow these steps to get your repository on GitHub.

## 1. Copy Files to Your Project

```bash
cd ~/Desktop/ferrous_systems/embedded_rust/pumping-station-hmi

# Copy the new files (README, LICENSE, etc.) into your project directory
# You can do this manually or with cp commands
```

Copy these files from wherever you downloaded them:
- `README.md` → replaces or creates README
- `LICENSE` → new file
- `.gitignore` → new file
- `CONTRIBUTING.md` → new file
- `SCREENSHOTS.md` → new file (optional reference)
- `setup_git.sh` → helper script

## 2. Make Setup Script Executable

```bash
chmod +x setup_git.sh
```

## 3. Run the Setup Script

```bash
./setup_git.sh
```

This will:
- Initialise git repository
- Add all files
- Create initial commit
- Configure GitHub remote
- Set branch to 'main'

## 4. Create Repository on GitHub

1. Go to: https://github.com/new
2. Repository name: `pumping-station-hmi`
3. Description: `Dual-pump pumping station HMI simulation in Rust`
4. Make it **Public**
5. **DON'T** tick any of the initialisation boxes (README, .gitignore, license)
6. Click "Create repository"

## 5. Push to GitHub

```bash
git push -u origin main
```

Enter your GitHub credentials when prompted (or use a personal access token).

## 6. Add Topics (Optional but Recommended)

On your repository page on GitHub, click "Add topics" and add:
- `rust`
- `embedded-systems`
- `nannou`
- `simulation`
- `control-systems`
- `scada`
- `industrial-automation`

## 7. Add Screenshots (When Ready)

1. Run the simulation: `cargo run --release`
2. Take some screenshots
3. Create a `screenshots/` directory in your repo
4. Add the images
5. Update README.md to include them

## 8. Verify Everything Looks Good

Visit your repository at: https://github.com/ghaworth/pumping-station-hmi

Check that:
- [ ] README displays correctly
- [ ] License shows in the right sidebar
- [ ] Code is syntax-highlighted
- [ ] Topics appear below the description
- [ ] Repository is public

## Manual Setup (If Script Fails)

If the script doesn't work, do these manually:

```bash
# Initialise git
git init

# Add files
git add .

# Commit
git commit -m "Initial commit: Dual-pump pumping station HMI simulation"

# Add remote
git remote add origin https://github.com/ghaworth/pumping-station-hmi.git

# Rename branch to main (if needed)
git branch -M main

# Push
git push -u origin main
```

## Troubleshooting

### "Repository not found" error
- Make sure you created the repository on GitHub first
- Check the repository name matches exactly: `pumping-station-hmi`

### Authentication issues
- GitHub deprecated password authentication
- Use a Personal Access Token instead:
  1. Go to: https://github.com/settings/tokens
  2. Generate new token (classic)
  3. Give it `repo` scope
  4. Use the token as your password when pushing

### "Updates were rejected" error
- GitHub repository has content (README, etc.) that you didn't pull
- Solution: `git pull origin main --allow-unrelated-histories`
- Then: `git push -u origin main`

## Next Steps

Once your repository is live:

1. **Add it to your CV/portfolio** - link to the GitHub repo
2. **Write a blog post** about the transition from PLCs to Rust
3. **Consider expanding it** - add the features from the roadmap
4. **Share it** on r/rust, r/embedded, LinkedIn

Good luck with your job search in embedded Rust!
