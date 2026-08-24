# Release Guide (Maintainer Only)

Instructions for creating releases, building binary distributions, and publishing packages for **Tetrus**.

## Prerequisites

```bash
# 1. Install cargo-release (one-time setup)
cargo install cargo-release

# 2. Authenticate with crates.io (one-time setup with token from https://crates.io/settings/tokens)
cargo login <your-token>
```

## Release Process

### 1. Pre-Release Checks

```bash
# Verify compilation
cargo check
cargo check --release

# Push existing commits
git push origin main

# Record demo (if UI/gameplay changed)
vhs demo.tape
git add assets/demo.gif demo.tape
git commit -m "docs: update demo recording"
```

### 2. Version Bump & Publish

```bash
# For bug fixes / patches (0.2.x):
cargo release patch --execute

# For new features (0.x.0):
cargo release minor --execute

# For major breaking changes (x.0.0):
cargo release major --execute
```

This command automatically:
- Updates version in `Cargo.toml` and `Cargo.lock`.
- Creates release commit (`chore(release): bump version to <version>`).
- Publishes new package version to **crates.io**.
- Creates annotated tag `v<version>`.
- Pushes commits and tags to GitHub (`git push origin main --tags`).

### 3. Automated CI / Distribution Pipeline

Pushing the `v*` tag triggers [.github/workflows/release.yml](.github/workflows/release.yml):
- **Builds**: Linux GNU (`.tar.gz`), Linux Musl (`.tar.gz`), Windows MSVC (`.zip`).
- **Publishes**: GitHub Releases with attached binary archives.
- **Installs**: Available immediately via `cargo binstall tetrus` or `cargo install tetrus`.
