<p align="center">
  <a href="https://gerbzz.github.io/SkinStrike/"><strong>SkinStrike website</strong></a>
  &nbsp; · &nbsp; <a href="https://github.com/Gerbzz/SkinStrike/releases/latest">Windows download</a>
  &nbsp; · &nbsp; <a href="https://gerbzz.github.io/SkinStrike/#ch-timeline">Gallery</a>
</p>

<p align="center">
  <img src="docs/branding/SkinStrike.webp" alt="Approved SkinStrike logo" width="144" height="144" />
</p>

<h1 align="center">SkinStrike</h1>

<p align="center">
  <strong>Explore a finish in layers — Rust-native 3D PBR texture painting, mesh-map baking, and safe export, paired with a preserved 2D finish editor.</strong>
</p>

<p align="center">
  Native Rust (egui + wgpu) &nbsp; · &nbsp; Windows x64 &nbsp; · &nbsp; <a href="https://github.com/Gerbzz/SkinStrike/blob/9e0a9696f07dbc95666396b5353ed2f7a9d5cf5c/LICENSE-MIT">MIT / Apache-2.0 (3D foundation)</a> &nbsp; · &nbsp; <a href="https://github.com/Gerbzz/SkinStrike/actions/workflows/release-windows.yml">Windows CI</a> &nbsp; · &nbsp; <a href="PROJECT.md">Architecture</a>
</p>

<p align="center">
  <a href="https://gerbzz.github.io/SkinStrike/"><img src="docs/assets/skinstrike-3d-workspace.png" width="100%" alt="SkinStrike 3D foundation displaying the built-in procedural SampleCrate with wood and moss layers, Parts, History, Layers, Properties, and Smart Materials shelf" /></a>
</p>

<p align="center">
  <sub>Genuine native capture of the SkinStrike 3D foundation (built-in procedural SampleCrate under hosted Mesa software Vulkan; <a href="docs/ACTIVE_3D_SCREENSHOT_PROVENANCE.md">provenance &amp; limits</a>). Not CS2 game assets or verified game-ready output.</sub>
</p>

## Three core workflows

<p align="center">
  <img src="docs/assets/skinstrike-overview.svg" alt="Paint in 3D, Bake & Mask, Export PBR" width="100%" />
</p>

## Quick start (Windows x64)

1. Download **`SkinStrike-windows-x64.zip`** from the [latest GitHub Release](https://github.com/Gerbzz/SkinStrike/releases/latest) and extract it to a local folder.
2. Verify the download in PowerShell against the release's `SkinStrike-windows-x64.zip.sha256` (or `build-manifest.json`):
   ```powershell
   Get-FileHash .\SkinStrike-windows-x64.zip -Algorithm SHA256
   ```
3. Run **`Launch-SkinStrike.ps1`** (or open **`SkinStrike.exe`** directly). Candidate runtime state (`data/`, `library/`, `ui-state.ron`) is isolated under `%LOCALAPPDATA%\SkinStrike`, and the upstream auto-updater is disabled.
4. Open an `.obj`, `.gltf`/`.glb`, `.fbx`, `.usd`, `.ply`, `.stl`, or `.subcraft` file (or start from the built-in demo), layer procedural materials and masks, bake mesh maps, and export textures safely (`persist_noclobber` prevents accidental overwrites).

> **Project status & migration scope:** SkinStrike currently houses two clearly separated Rust codebases: the **primary 3D foundation candidate** at `foundation/subcraft/` (derived from **Aalzard/SubCraft 0.8.4**, pinned at `9e0a9696`) and the **preserved legacy 2D finish editor** in the root crate (`Cargo.toml`, `src/`). No automatic conversion from legacy 2D JSON projects to `.subcraft` exists, and Counter-Strike 2 native material round trips remain a separate acceptance gate. See [`PROJECT.md`](PROJECT.md) and [`docs/FOUNDATION_CANDIDATE.md`](docs/FOUNDATION_CANDIDATE.md) for full provenance.

## Inside the workspace

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/skinstrike-pbr-pathtracer.jpg"><img src="docs/assets/skinstrike-pbr-pathtracer.jpg" width="100%" alt="Path-traced PBR spheres rendered with clear coat, gold, subsurface, glass, and velvet sheen" /></a>
      <br/><strong>Real-time PBR &amp; path tracer</strong><br/>
      SubCraft 0.8.4 engine viewport with clear coat, sheen, anisotropy, subsurface, glass, displacement, HDRI lighting, and F10 path-traced rendering.
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/skinstrike-material-shelf.jpg"><img src="docs/assets/skinstrike-material-shelf.jpg" width="100%" alt="Sixty material balls from the procedural and smart material shelf" /></a>
      <br/><strong>Procedural &amp; smart material shelf</strong><br/>
      51 procedural materials with Wear, Age, and Dirt sliders, 90 smart materials, material filters, plus `.sbsar` and MaterialCraft graph layers.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/skinstrike-smart-masks.jpg"><img src="docs/assets/skinstrike-smart-masks.jpg" width="100%" alt="Smart mask generators including Dust Occlusion, Ground Dirt, Moss, Edges Scratched, and Oxidation" /></a>
      <br/><strong>Mesh-map baking &amp; smart masks</strong><br/>
      Bake Normal, World Normal, AO, Curvature, Thickness, Position, ID, Height, and Bent Normal maps to drive 63 smart masks and wear generators.
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/skinstrike-paint-editor.png"><img src="docs/assets/skinstrike-paint-editor.png" width="100%" alt="Preserved Rust 2D SkinStrike editor with paint layer, alpha channel modes, CS2 material intent, and UV reference" /></a>
      <br/><strong>Preserved 2D finish editor &amp; gallery</strong><br/>
      Non-destructively retained root crate (`skinstrike-ui` + `skinstrike` CLI) for layered PNG finishes, explicit alpha import, UV guides, and <a href="docs/assets/skinstrike-creator-gallery.png">local collections</a>.
    </td>
  </tr>
</table>

## Development & architecture

<details>
<summary><strong>Workspace guide</strong> · 20-crate 3D foundation + preserved 2D finish crate</summary>

| Path / Package | Role |
| --- | --- |
| [`foundation/subcraft/apps/subcraft`](https://github.com/Gerbzz/SkinStrike/tree/9e0a9696f07dbc95666396b5353ed2f7a9d5cf5c/apps/subcraft) | Packaged 3D desktop binary (`SkinStrike.exe` under `--features skinstrike-candidate,windows-gui`). |
| [`foundation/subcraft/crates/ui`](https://github.com/Gerbzz/SkinStrike/tree/9e0a9696f07dbc95666396b5353ed2f7a9d5cf5c/crates/ui) & [`app`](https://github.com/Gerbzz/SkinStrike/tree/9e0a9696f07dbc95666396b5353ed2f7a9d5cf5c/crates/app) | `egui` + `egui_dock` workspace, session state, undoable commands, and SkinStrike candidate isolation/branding. |
| [`foundation/subcraft/crates/render`](https://github.com/Gerbzz/SkinStrike/tree/9e0a9696f07dbc95666396b5353ed2f7a9d5cf5c/crates/render) | `wgpu` GPU PBR viewport, HDRI studio lighting, post-processing, and path-traced rendering mode. |
| [`foundation/subcraft/crates/paint`](https://github.com/Gerbzz/SkinStrike/tree/9e0a9696f07dbc95666396b5353ed2f7a9d5cf5c/crates/paint) & [`compositor`](https://github.com/Gerbzz/SkinStrike/tree/9e0a9696f07dbc95666396b5353ed2f7a9d5cf5c/crates/compositor) | Seam-aware 3D/2D UV projection brush engine and per-tile f16 copy-on-write layer compositor (`rayon`). |
| [`foundation/subcraft/crates/bake`](https://github.com/Gerbzz/SkinStrike/tree/9e0a9696f07dbc95666396b5353ed2f7a9d5cf5c/crates/bake) & [`mesh`](https://github.com/Gerbzz/SkinStrike/tree/9e0a9696f07dbc95666396b5353ed2f7a9d5cf5c/crates/mesh) | BVH mesh-map baker (Normal, AO, Curvature, Thickness, Bent Normal) and OBJ/glTF/FBX/USD/Alembic/PLY/STL loader. |
| [`foundation/subcraft/crates/materials`](https://github.com/Gerbzz/SkinStrike/tree/9e0a9696f07dbc95666396b5353ed2f7a9d5cf5c/crates/materials), [`assets`](https://github.com/Gerbzz/SkinStrike/tree/9e0a9696f07dbc95666396b5353ed2f7a9d5cf5c/crates/assets), [`sbsar`](https://github.com/Gerbzz/SkinStrike/tree/9e0a9696f07dbc95666396b5353ed2f7a9d5cf5c/crates/sbsar), [`materialcraft`](https://github.com/Gerbzz/SkinStrike/tree/9e0a9696f07dbc95666396b5353ed2f7a9d5cf5c/crates/materialcraft) | Procedural materials, smart masks, `.sbsar` Substance archives, and `.mcmat`/`.mcraft`/`.sbs` graph layers. |
| [`foundation/subcraft/crates/export`](https://github.com/Gerbzz/SkinStrike/tree/9e0a9696f07dbc95666396b5353ed2f7a9d5cf5c/crates/export) & [`project`](https://github.com/Gerbzz/SkinStrike/tree/9e0a9696f07dbc95666396b5353ed2f7a9d5cf5c/crates/project) | Safe staged no-clobber texture export, `.subcraft` / `.spp` project handling, and engine export templates. |
| [`foundation/subcraft/apps/subcraft-mcp`](https://github.com/Gerbzz/SkinStrike/tree/9e0a9696f07dbc95666396b5353ed2f7a9d5cf5c/apps/subcraft-mcp) | Headless MCP server and Rhai scripting automation over the texturing engine. |
| [`Cargo.toml`](Cargo.toml) & [`src/`](src/) | Preserved legacy Rust 2D editor (`skinstrike-ui`, `skinstrike` CLI) for portable v2 JSON 2D finish projects. |

</details>

<details>
<summary><strong>Build and verify on Windows</strong></summary>

### Source & branding checks (no compilation required)

```powershell
cargo metadata --no-deps --manifest-path Cargo.toml --format-version 1 | Out-Null
cargo metadata --no-deps --manifest-path foundation/subcraft/Cargo.toml --format-version 1 | Out-Null
python scripts/check_approved_branding.py
python foundation/subcraft/scripts/check_skinstrike_branding.py
./SkinStrike-3D.ps1 -Action Info
```

### Build the 3D foundation (`SkinStrike.exe`, Rust 1.95+)

```powershell
cargo build --locked --manifest-path foundation/subcraft/Cargo.toml -p subcraft --bin subcraft --features skinstrike-candidate,windows-gui --target x86_64-pc-windows-msvc --profile dist
```

### Build & test the preserved 2D editor (Rust 1.89+)

```powershell
cargo test --locked --features native-ui
cargo build --locked --features native-ui --bins
cargo run --locked --features native-ui --bin skinstrike-ui
```

CLI commands for the preserved 2D finish workflow:

```powershell
cargo run --locked --bin skinstrike -- inspect <source.png> <new-report.json>
cargo run --locked --bin skinstrike -- new <source.png> <new-project.json>
cargo run --locked --bin skinstrike -- add-color <project.json> <name> <r> <g> <b> <opacity>
cargo run --locked --bin skinstrike -- export <project.json> <new-output.png>
```

</details>

<details>
<summary><strong>Preserved 2D workflow, file roles, limits &amp; provenance docs</strong></summary>

The preserved legacy 2D editor composes a finish from a base PNG, color washes, positioned artwork PNGs, and hand-painted round-brush strokes, with explicit alpha channel handling (preserve base alpha, composite coverage, or opaque grayscale PNG import), optional UV alignment guide, CS2 material intent metadata, and a local collection gallery ([historical 2D library preview](docs/assets/skinstrike-creator-gallery.png), [native creator acceptance](docs/NATIVE_CREATOR_ACCEPTANCE.md), [core persistence review](docs/CORE_PERSISTENCE_ACCEPTANCE.md)).

| File | Role |
| --- | --- |
| Source `.png` | Original input; embedded into a version 2 project on import |
| Finish project `.json` | Versioned layers, channel settings, embedded assets, and integrity hashes |
| Inspection report `.json` | Dimensions, alpha counts, and source SHA-256 fingerprint |
| Export `.png` | Full-resolution output; project and source-image paths are protected |

- **2D limits:** 128 layers, 80 characters per layer name, 4096 px per PNG side, 32 MiB per PNG, 64 MP across unique referenced decoded assets, 256 MiB per project JSON, 1024 px preview cap (full canvas on export). Saves coordinate through a sibling `.<project-filename>.skinstrike-save.lock` file.
- **CS2 reference:** Valve's [Weapon Finishes Guide](https://www.counter-strike.net/workshop/workshopfinishes/) and [Workshop Resources](https://www.counter-strike.net/workshop/workshopresources). No Valve assets are bundled here; verify final wear, shading, and appearance in CS2 Workshop Tools.
- **Verification history:** See [`docs/FOUNDATION_CANDIDATE.md`](docs/FOUNDATION_CANDIDATE.md), [`docs/verification/2026-10-21-subcraft-native-gates.md`](docs/verification/2026-10-21-subcraft-native-gates.md), and [`docs/FOUNDATION_CHOICE_2026-10-15.md`](docs/FOUNDATION_CHOICE_2026-10-15.md).

</details>

## Releases, licensing & credits

- **Windows CI & verification:** Official portable bundles (`SkinStrike-windows-x64.zip`, `SkinStrike-windows-x64.zip.sha256`, and `build-manifest.json`) are built on `windows-latest` via [`.github/workflows/release-windows.yml`](.github/workflows/release-windows.yml) with Azure Artifact Signing support and Authenticode verification when signing credentials are configured.
- **3D foundation license & upstream attribution (`foundation/subcraft/`):** Derived from [Aalzard/SubCraft](https://github.com/Aalzard/subcraft) `0.8.4` (`2f235b50`), dual-licensed under [MIT License](https://github.com/Gerbzz/SkinStrike/blob/9e0a9696f07dbc95666396b5353ed2f7a9d5cf5c/LICENSE-MIT) or [Apache License 2.0](https://github.com/Gerbzz/SkinStrike/blob/9e0a9696f07dbc95666396b5353ed2f7a9d5cf5c/LICENSE-APACHE). Bundled third-party notices remain intact: [Inter](https://rsms.me/inter/) font (SIL OFL 1.1), [Phosphor Icons](https://phosphoricons.com) (MIT), and CC0 starter-pack, HDRI environment, and grunge credits (`foundation/subcraft/assets/*/CREDITS-CC0.txt`).
- **Root repository source (`Cargo.toml`, `src/`):** This root repository grants no public license for its legacy 2D project source. Third-party crates retain their own licenses.
- **PWDS brand artwork:** Built by [ProWebDevSolutions](https://prowebdevsolutions.com) (`@Gerbzz`). The company mark uses the official [PWDS logo](https://github.com/Gerbzz/PWDS-Website/blob/main/public/prowebdevsolutions-logo.png) and [orange dark-mode mark](https://prowebdevsolutions.com/images/prowebdevsolutions-logo-orange.svg); the SkinStrike app icon above is approved v2 PWDS Strike artwork.

<p align="center">
  <a href="https://prowebdevsolutions.com"><picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/branding/PWDS-logo-orange.svg">
    <img src="assets/branding/PWDS-logo.png" alt="ProWebDevSolutions logo" width="110">
  </picture></a>
</p>
