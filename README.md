<p align="center">
  <img src="unicraft/assets/branding/unicraft-logo-dark.svg" alt="Unicraft Logo" width="200" />
</p>

<h1 align="center">Unified Engineering Suite</h1>

[![UniCraft CI](https://github.com/UniCraft-Foundation/UniCraft/actions/workflows/ci.yml/badge.svg)](https://github.com/UniCraft-Foundation/UniCraft/actions/workflows/ci.yml)
[![UniCraft Release](https://github.com/UniCraft-Foundation/UniCraft/actions/workflows/release.yml/badge.svg)](https://github.com/UniCraft-Foundation/UniCraft/actions/workflows/release.yml)
[![Repository](https://img.shields.io/badge/GitHub-UniCraft--Foundation%2FUniCraft-blue?logo=github)](https://github.com/UniCraft-Foundation/UniCraft)
[![License: MIT/Apache-2.0](https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-green.svg)](https://github.com/UniCraft-Foundation/UniCraft)

UniCraft is an advanced, production-grade cross-platform engineering environment hosted at [https://github.com/UniCraft-Foundation/UniCraft](https://github.com/UniCraft-Foundation/UniCraft) that unifies six core engineering disciplines into a single native application:

1. **MCAD** (Mechanical Computer-Aided Design): Parametric 3D mechanical computer-aided design, sheet metal, assemblies, and B-rep modeling.
2. **ECAD** (Electronic Computer-Aided Design): Printed circuit board design, schematics, routing, and layer stackups.
3. **SIM** (Engineering Simulation): Physics simulation, thermal, structural FEM, and fluid dynamics analysis.
4. **CAM** (Computer-Aided Manufacturing — *Planned*): CNC machining, toolpath generation, manufacturing process planning, and G-code generation.
5. **Data** (Data Analysis & Scientific Visualization — *Planned*): 2D/3D scientific data analysis, visualization, and simulation post-processing.
6. **TREE** (Version Control — *Planned*): Integrated engineering document version control, change tracking, revision management, and branching/merging.

## Key Features

- **Active-First Top-Right Workspace Switcher**: Instantly switch between MCAD, ECAD, SIM, CAM, Data, and TREE workspaces with active application expansion and persistent state.
- **First-Launch Onboarding Wizard**: Guided setup to choose primary engineering workflows.
- **Central UniCraft Settings Hierarchy**: Global preferences (appearance, grid, typography, scale, navigation, AI) combined with native sub-settings for each engineering domain.
- **Shared AI Engineering Assistant**: Persistent floating assistant panel providing cross-domain engineering guidance, natural language queries, and autonomous tool dispatch.
- **Automatic Inter-App Data Bridge**: Seamless geometry and material transfer when transitioning from MCAD solid bodies to SIM simulation.
- **GPU-Accelerated Viewports**: Fully integrated Wgpu rendering pipelines for 3D MCAD viewports, PCB canvases, and SIM mesh visualization.

## Building & Running

Ensure you have Rust 1.85+ installed with Cargo and wgpu dependencies.

```bash
# Clone repository
git clone https://github.com/UniCraft-Foundation/UniCraft.git
cd UniCraft

# Build the unified engineering suite
cargo build --release -p unicraft

# Run UniCraft
cargo run --release -p unicraft
```

## Cross-Platform Distribution & CI/CD Automation

UniCraft features automated multi-OS CI/CD pipelines via GitHub Actions targeting Linux, macOS, and Windows:

- **Continuous Integration (`.github/workflows/ci.yml`)**: Automated builds, formatting checks, Clippy lints, and unit tests across Linux (`ubuntu-latest`), macOS (`macos-latest`), and Windows (`windows-latest`).
- **Release Automation (`.github/workflows/release.yml`)**: Automated release packaging triggered on version tags (`v*`) and manual workflow dispatch (`workflow_dispatch`). Produces:
  - **Linux (`x86_64-unknown-linux-gnu`)**: Tarball (`unicraft-linux-x86_64.tar.gz`)
  - **Windows (`x86_64-pc-windows-msvc`)**: Portable zip (`unicraft-windows-x86_64.zip`) & standalone executable
  - **macOS Apple Silicon (`aarch64-apple-darwin`)**: macOS binary tarball (`unicraft-macos-aarch64.tar.gz`)
  - **macOS Intel (`x86_64-apple-darwin`)**: macOS Intel binary tarball (`unicraft-macos-x86_64.tar.gz`)
  - **SHA256 Checksums**: Automated release artifact checksum generation (`checksums-sha256.txt`)

## Workspace Architecture

- `unicraft`: Primary application executable, shell orchestration, onboarding, settings, and navigation.
- `unicraft-shared`: Shared configuration, theme engine, vector SVG icon pipeline, grid renderer, and workspace types.
- `apps/solidcraft`: MCAD engineering suite.
- `apps/pcbcraft`: ECAD engineering suite.
- `apps/fieldcraft`: SIM physics simulation suite.

## Contributing & Pull Requests

Contributions and Pull Requests are welcome at [https://github.com/UniCraft-Foundation/UniCraft/pulls](https://github.com/UniCraft-Foundation/UniCraft/pulls).

## License

MIT OR Apache-2.0
