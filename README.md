# Conchy Shot

Drag across one or more Wayland displays to capture a region. Add arrows, text and numbered steps before saving a PNG or copying it to the clipboard.

[Conchy OS](https://github.com/conchy-os/conchy-os) · [Screen recording](https://github.com/conchy-os/conchy-rec) · [Portal](https://github.com/conchy-os/conchy-portal) · [Draw](https://github.com/conchy-os/conchy-draw)

![Three steps marked on a diagram with the annotation toolbar below the selection](docs/media/annotate.jpg)

## Capture a region

Run `conchy-shot`, drag a selection and press **S** to place numbered markers. **A** draws an arrow, **B** pixelates an area and **Ctrl+Z** undoes a mark. Use `--per-output` to keep a selection on one monitor. For scripts, `conchy-shot --select` prints only the geometry.

## Default Keybindings

| Key | Action |
| :--- | :--- |
| `Space` / `Return` | Confirm capture and save to disk / copy to clipboard |
| `Ctrl+C` | Copy to clipboard only (without saving to file) |
| `Ctrl+S` | Save to file and copy to clipboard |
| `Ctrl+Z` | Undo last annotation |
| `Escape` | Cancel / Dismiss overlay |
| `A` | Switch to **Arrow** tool |
| `R` | Switch to **Rectangle** tool |
| `P` | Switch to **Pencil** (freehand) tool |
| `B` | Switch to **Blur / Pixelate** tool |
| `S` | Switch to **Step Marker** tool |
| `T` | Switch to **Text** tool |
| `V` | Switch to **Select / Move** mode |
| `C` | Cycle drawing color palette |
| `Left` / `Right` / `Up` / `Down` | Nudge selection rectangle |
| `Shift` + Arrow Keys | Resize selection rectangle |
| `Tab` / `Shift+Tab` | Cycle focused monitor |

---

## Configuration (`shot.kdl`)

Place configuration at `~/.config/conchy/shot.kdl` (or `~/.config/conchy-shot/config.kdl`):

```kdl
// Conchy Shot Configuration

// Multi-monitor mode: "unified" (single canvas across all screens) or "per-output"
multi-monitor "unified"

// Save path pattern (supports strftime format)
save-path "~/Pictures/Screenshots/Screenshot_%Y-%m-%d_%H-%M-%S.png"

// Clipboard integration
copy-to-clipboard-on-save true

// UI Preferences
ui {
    ring-menu true
    theme "default"
    stroke-width 3.5
}
```

---

## Usage

```bash
# Interactive selection (default when invoked with no arguments)
conchy-shot

# Interactive selection with explicit options
conchy-shot area --unified
conchy-shot area --per-output

# Fullscreen output capture
conchy-shot screen
conchy-shot screen --output DP-1

# Print resolved config path
conchy-shot config-path
```

---

## Building from Source

```bash
git clone https://github.com/conchy-os/conchy-shot.git
cd conchy-shot
cargo build --release
target/release/conchy-shot --help
```

---

## License

GPL-3.0-or-later.
