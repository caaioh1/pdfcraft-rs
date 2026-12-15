# LePDF app icon ("Camadas")

<img src="pdfcraft-small.svg" alt="LePDF app icon: two layered sheets with an L on a dark tile" width="128">

**Motif:** two sheets of paper in layers ("camadas"): a back sheet up and to the right, a front sheet
down and to the left overlapping it, and a bold, square-capped "L" on the front sheet.

**Palette:** exactly three colours.

| Colour | Hex | Used for |
|---|---|---|
| Graphite | `#1C1D21` | the tile and the "L" |
| Accent | `#7C8CFF` | the back sheet |
| Paper | `#ECEDF0` | the front sheet |

**Tile:** `viewBox="0 0 512 512"`, a full-bleed rounded square with `rx=112` (the 160-unit drawing scaled
by 3.2). Windows and Linux icons use the full-bleed tile. macOS icons put it on Apple's grid (an 824 px
body centred on a transparent 1024 px canvas).

**Provenance:** our own original work, drawn by hand as SVG in this repository (rectangles and one path;
no fonts, images or traced artwork). The file names keep `pdfcraft`, the app's id, so packaging and
installed copies find them. Licence: [LICENSE.txt](LICENSE.txt) (`MIT OR Apache-2.0`, like the repo).

## Files

| File | What it is |
|---|---|
| `pdfcraft.svg` | the master vector (512 viewBox); every PNG, `.ico` and `.icns` is rendered from it |
| `pdfcraft-small.svg` | the same drawing on its 160-unit grid; the in-app mark (`crates/ui-egui/src/brand.rs`) and this README |
| `pdfcraft-1024.png` | 1024 px on Apple's grid; also the runtime Dock icon on macOS |
| `pdfcraft.icns` | macOS icon (16–1024 px) |
| `pdfcraft.ico` | Windows icon (16–256 px), embedded in `pdfcraft.exe` by `apps/pdfcraft/build.rs` |
| `pdfcraft-document.svg` | Windows PDF file icon master: a Lucide document outline with accent lines and a small Camadas badge; no font dependency |
| `pdfcraft-document.ico` | Windows PDF file icon (16–256 px), embedded as resource 2 in `pdfcraft.exe` |
| `hicolor/<n>x<n>/apps/ai.storyteller.pdfcraft.png` | Linux hicolor theme, 16–512 px; the 256 px one is the runtime icon on Windows and Linux |
| `hicolor/scalable/apps/ai.storyteller.pdfcraft.svg` | Linux scalable icon (copy of the master) |

Where it shows: `apps/pdfcraft/src/main.rs` sets the window icon (Dock, taskbar, Alt-Tab, launcher) and the
Wayland app id `ai.storyteller.pdfcraft`; `packaging/linux/ai.storyteller.pdfcraft.desktop` names the
hicolor icon.

Windows PDF files use resource 2 (`"pdfcraft.exe",-2`) when LePDF is chosen as the default
reader; the app keeps resource 1. The document outline is adapted from Lucide `file-text`
1.49.0 (ISC); its Camadas badge is original (`MIT OR Apache-2.0`), covered by
[LICENSE-document.txt](LICENSE-document.txt). Both icons are embedded, requiring no runtime
sidecar. This provides a file type icon; first-page thumbnails still need a thumbnail provider.

## Regenerate

```sh
packaging/icons.sh        # needs resvg and python3 (or py); writes the .icns with iconutil on macOS, in Python elsewhere
cargo xtask assets        # then update the sha256 values in ATTRIBUTION.toml and run with --write
```
