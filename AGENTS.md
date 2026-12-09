# Conchy Shot (`conchy-shot`) — Agent Guidelines

`conchy-shot` is the standalone Wayland screenshot and annotation utility for **Conchy OS**, providing a unified multi-monitor canvas, `zwlr_layer_shell_v1` overlay selection, real-time mosaic pixelation/blur, and Cairo/Pango annotations.

## Shared Conchy OS Rules

- **Rolling release**: Conchy OS follows a rolling-release model — do not introduce version numbers or release-version branches in repo docs or workflows (beyond required `Cargo.toml` metadata).
- **Pure Rust**: All our own code is written in pure Rust. Never introduce GTK or Qt dependencies.
- **One utility = one task**: Keep `conchy-shot` strictly scoped to Wayland screenshot capture, interactive region selection, annotation, and persistence/clipboard output. Do not pull compositor, portal, bar, or session-manager responsibilities into this crate.
- **Target distributions**: **Void Linux (`glibc` / `runit` / `xbps`)** is the primary target; **Arch Linux** is secondary.
- **Branching model**: Single long-lived branch `main`. Create short-lived PR branches when needed and delete them after merge.
- **Roadmap workflow**: Cross-repo milestones and task statuses are tracked in `conchy-os/ROADMAP.md` and `conchy-os/roadmap.json` inside the `conchy-os` repository; follow [`../conchy-os/.agents/skills/conchy-dev/SKILL.md`](../conchy-os/.agents/skills/conchy-dev/SKILL.md).
- **Comment language**: Write all code comments and docstrings in **English**.

## Safety & Session Isolation Rules

- **NEVER touch the user's live desktop session**: Do not run `hyprctl`, compositor IPC commands, `pkill`, or start daemons against the host Wayland/D-Bus session.
- **NEVER launch interactive `conchy-shot` or `conchy-shot screen` in the live user session without explicit user intent**:
  - `conchy-shot` (default) and `conchy-shot area` take an exclusive `zwlr_layer_shell_v1` `Layer::Overlay` pointer/keyboard grab across all displays.
  - Both `area` and `screen` capture the live display, spawn the detached `clipboard-serve` Wayland clipboard holder, and emit desktop notifications.
  - Only non-capturing metadata/help invocations (`conchy-shot --help`, `conchy-shot config-path`) are safe to run without display side effects.
- **Isolate `XDG_CONFIG_HOME` in tests/scripts**: Always point `XDG_CONFIG_HOME` (and `HOME` if needed) to a temporary directory created with `mktemp -d` before running anything that reads or writes config directories. Remember the `dconf`/`gsettings` trap — never run tools that write into the real user `~/.config` or `dconf` database.
- **Never use `pkill -f` matching your own command**: A pattern matching your own shell or command line will kill the executing shell itself.
- **Never load unverified `.so` files**: Do not inject or `LD_PRELOAD` unverified shared objects.

## Repository Specifics

- **No sibling path dependencies**: `Cargo.toml` must not depend on sibling repositories via local `path = "../..."` dependencies.
- **Dual crate layout**: `src/lib.rs` exports `conchy_shot`, and `src/main.rs` is the thin CLI entry point (`conchy-shot`) importing from `conchy_shot`.
- **Configuration**:
  - Primary KDL config: `~/.config/conchy/shot.kdl` (or `~/.config/conchy-shot/config.kdl`); reference example in `config/shot.kdl`.
  - TOML fallback: `~/.config/conchy/shot.toml` (or `~/.config/conchy-shot/config.toml`).
- **CLI modes**:
  - `conchy-shot` / `conchy-shot area`: Interactive region selection and annotation overlay (`--unified`, `--per-output`, `--write-to-disk`, `--show-pointer`, `--path <PATH>`, `--portal-output <PATH>`, `--select`).
  - `--select`: Geometry-only selection mode (compatible with `conchy-rec --geometry`). Prints the selected region as `X,Y WxH` on stdout without saving, copying to clipboard, or sending notifications, and exits `0` on selection or `1` on cancellation.
  - `--portal-output <PATH>`: Portal integration mode used by `xdg-desktop-portal-conchy`. Writes the selected area as a PNG to `<PATH>` only (no clipboard copy, no notification, no configured save path) and exits `0` on save or `1` on cancellation.
  - `conchy-shot screen`: Direct whole-output capture (`--output <NAME>`, `--write-to-disk`, `--show-pointer`, `--path <PATH>`).
  - `conchy-shot config-path`: Prints the resolved config path without starting Wayland capture.
  - `conchy-shot clipboard-serve` (hidden): Detached Wayland clipboard server spawned internally by `clipboard::copy_png_to_clipboard`.

## Build & Verification

### Void Linux (`glibc`) Build Dependencies

```sh
xbps-install -y pkg-config gcc pango-devel cairo-devel glib-devel wayland-devel dbus-devel libdrm-devel libgbm-devel libxkbcommon-devel vulkan-loader-devel MesaLib-devel libglvnd-devel dejavu-fonts-ttf
```

(`dejavu-fonts-ttf` provides system `sans`/`mono` fonts required by Pango layout tests in minimal containers.)

### Cargo Commands

Always run these before finishing any change:

```sh
cargo build --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
