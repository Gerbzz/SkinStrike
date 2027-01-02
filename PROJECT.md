# SkinStrike

**Explore a finish in layers.** — Part of the **PWDS Strike** desktop suite (`Gerbzz/SkinStrike`).

## Architecture

SkinStrike currently houses two clearly separated Rust codebases:

1. **Primary 3D Foundation Candidate (`foundation/subcraft/`)**
   - Git submodule derived from **Aalzard/SubCraft 0.8.4** (`2f235b5029882f3802634aa6f246f6ba7ac1326e`), pinned locally at candidate commit `ac37ecebba405835d409694602b6a67e42ce39d3`.
   - 20-crate Rust workspace (edition 2024, MSRV 1.95, `MIT OR Apache-2.0`) using `egui`/`eframe` + `wgpu` for GPU PBR viewport preview, 3D painting, baking, procedural fills, and texture export.
   - Packaged binary: `SkinStrike.exe` (built from package/bin `subcraft` with `--features skinstrike-candidate,windows-gui --profile dist`), launched via `Launch-SkinStrike.ps1` in portable builds or `./SkinStrike-3D.ps1` during source evaluation.
2. **Preserved Legacy 2D Editor (`Cargo.toml`, `src/`)**
   - Standalone Rust crate `skinstrike` v0.1.0 (edition 2024, MSRV 1.89) providing the `skinstrike-ui` eframe/egui desktop editor (`--features native-ui`) and `skinstrike` CLI for portable v2 JSON 2D finish projects.
   - Retained non-destructively; no automatic conversion from legacy JSON to `.subcraft`.

## Upstream Baseline & Dependencies

| Field | Value |
| --- | --- |
| Upstream foundation | `https://github.com/Aalzard/subcraft.git` |
| Upstream version / commit | `0.8.4` (`2f235b5029882f3802634aa6f246f6ba7ac1326e`) |
| Pinned candidate commit | `ac37ecebba405835d409694602b6a67e42ce39d3` |
| Previous 0.1.7 baseline | `71e49fde7e4e1dba188a6589c9e5a139d1e3d9d5` (preserved in `foundation/PROVENANCE.json`) |
| Note on `storytold/*` refs | `foundation/subcraft/Cargo.toml` and `crates/materialcraft/Cargo.toml` pin upstream Rust library crates (`photocraft-psd`, `materialcraft-*`) by commit hash; these are compile-time dependencies, not updater endpoints. |

## Strike Branding & Customizations

- **Approved Artwork**: `assets/branding/SkinStrike.png` (512×512, SHA-256 `0ec3f8ee04c3631f76008956a9e0586052c3743228fede7aefde32f3fbe8bec6`), `assets/branding/SkinStrike.ico` / `foundation/subcraft/assets/branding/SkinStrike.ico` (7-size Windows ICO, SHA-256 `87670bec1f132f5f94e4516a63683ae720aa79aa74428f0789689a01e522cab1`), and lossless `docs/branding/SkinStrike.webp`.
- **Candidate Feature Isolation (`--features skinstrike-candidate`)**:
  - Sets app name, header mark, window icon, Windows EXE icon/metadata (`build.rs`), and version text to **SkinStrike**.
  - Disables the upstream updater (`state.updater` is `None`; `--apply-update`, `--resume-update`, `--check-updates`, and `--auto-update-fixture` are rejected).
  - Isolates runtime state to `SKINSTRIKE_CANDIDATE_HOME` (`data/`, `library/`, `ui-state.ron`) and rejects symlink/reparse redirects.
  - Default portable data directory: `%LOCALAPPDATA%\SkinStrike`.
- **Safe Export Publication**: Native directory exports validate filenames/case collisions before rendering, stage complete encoded outputs, and publish with `persist_noclobber`.
- **Upstream Hygiene**: Upstream CI workflows, agent config, signpath config, and upstream branding assets were removed on branch `upgrade/craft-20261225`; `LICENSE-MIT`, `LICENSE-APACHE`, Inter/Phosphor font licenses, and CC0 asset credits remain intact.

## Launcher Metadata

Machine-readable metadata lives in [`strike-app.json`](strike-app.json) (`id: "skinstrike"`, `repo: "Gerbzz/SkinStrike"`, `lane: "bucket_a"`, `binary_name: "SkinStrike.exe"`, `portable_zip_pattern: "SkinStrike-windows-x64.zip"`, `appdata_dir: "%LOCALAPPDATA%\\SkinStrike"`).

## Build & Verification

### Source checks (no compilation required)
```powershell
cargo metadata --no-deps --manifest-path Cargo.toml --format-version 1 | Out-Null
cargo metadata --no-deps --manifest-path foundation/subcraft/Cargo.toml --format-version 1 | Out-Null
python scripts/check_approved_branding.py
python foundation/subcraft/scripts/check_skinstrike_branding.py
./SkinStrike-3D.ps1 -Action Info
```

### Build 3D Foundation (Windows x64)
```powershell
cargo build --locked --manifest-path foundation/subcraft/Cargo.toml -p subcraft --bin subcraft --features skinstrike-candidate,windows-gui --target x86_64-pc-windows-msvc --profile dist
```

### Build Legacy 2D Editor (optional)
```powershell
cargo test --locked --features native-ui
cargo build --locked --features native-ui --bins
```

## Windows Release Workflow

[`.github/workflows/release-windows.yml`](.github/workflows/release-windows.yml) runs on `windows-latest` via `workflow_dispatch` or `v*` tags:

1. Checks out `SkinStrike` with `submodules: recursive`.
2. Builds `foundation/subcraft` with `--features skinstrike-candidate,windows-gui --profile dist`.
3. Stages `SkinStrike.exe`, `Launch-SkinStrike.ps1`, licenses, third-party notices, docs, and `build-manifest.json` into `SkinStrike-windows-x64.zip`.
4. Computes SHA-256 checksums (`SkinStrike-windows-x64.zip.sha256` and outer `build-manifest.json`).
5. Uploads workflow artifacts and publishes a GitHub Release automatically on `v*` tags.

> **Submodule publish note:** Ensure the pinned `foundation/subcraft` commit referenced by `foundation/candidate.json` is reachable on `Gerbzz/SkinStrike.git` before running hosted workflows on GitHub.
