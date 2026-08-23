# Release Guide (Maintainer Only)

Instructions for creating releases, building binary distributions, and publishing packages for **Tetrus**.

## Prerequisites

```bash
cargo install cargo-release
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

### 2. Version Bump & Tagging

```bash
# Release via GitHub Releases (without crates.io publish)
cargo release patch --no-publish --execute
cargo release minor --no-publish --execute
cargo release major --no-publish --execute

# Or if publishing to crates.io (requires one-time `cargo login <token>`):
cargo release patch --execute
cargo release minor --execute
cargo release major --execute
```

This command automatically:
- Updates version in `Cargo.toml` and `Cargo.lock`.
- Creates the release commit (`chore(release): bump version to <version>`).
- Creates annotated tag `v<version>`.
- Pushes commits and tags to GitHub (`git push origin main --tags`).

### 3. Automated CI / Distribution Pipeline

Pushing the `v*` tag triggers [.github/workflows/release.yml](.github/workflows/release.yml):
- **Builds**: Linux GNU (`.tar.gz`), Linux Musl (`.tar.gz`), Windows MSVC (`.zip`).
- **Publishes**: GitHub Releases + SHA256 checksums.
- **Installs**: Available immediately via `cargo binstall tetrus`.
