<h1 align="center">Mischief Pro - Digital Painting and Illustration Software on Windows 10/11</h1>

<p align="center"><i>Mischief Pro is a digital painting and illustration application built around an infinite canvas and a fluid brush engine. It is made for concept artists, comic illustrators, and anyone who sketches and paints directly on a Windows tablet or pen display. The program balances freehand natural media with vector-based stroke tools, so loose drafts and finished line art can live in the same file.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-7e57c2?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Mischief Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://ozturkbrenda.github.io/mischief-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Mischief Pro

Mischief Pro is a painting and drawing program from Foundry, the studio behind the original Mischief. It sits in the same category as Photoshop, Krita, and Clip Studio Paint, but its defining trait is an infinite canvas that zooms without a fixed pixel grid, paired with a brush engine that keeps strokes crisp at any zoom level. Unlike raster-only editors, its vector stroke tools let you redraw, reshape, and rescale line work after the fact without introducing jagged edges.

The program was designed for artists working on Windows 10 and 11 with a pressure-sensitive pen, and it handles the formats illustrators already use: native Mischief files, layered PSD imports and exports, and standard raster images like PNG and TIFF. It fits naturally alongside a raster editor for finishing touches or a comic layout tool for lettering, and most artists keep it open as the place where sketches and painted passages are actually made.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 4 GB | 16 GB or more |
| GPU | DirectX 10 capable, 512 MB VRAM | DirectX 12 capable, 2 GB VRAM |
| Storage | 2 GB free space | 10 GB free space on an SSD |
| Input | Mouse or basic pen tablet | Pressure-sensitive pen display |

## What It Does

* Renders brush strokes on an infinite canvas that zooms from a full-page view down to individual stroke detail without losing sharpness.
* Organizes artwork into layer groups that can be collapsed, reordered, and shown or hidden as a unit while painting.
* Lets you build custom brushes by adjusting tip shape, spacing, texture, and pressure response, then save them to a personal library.
* Draws vector strokes that remain editable after the fact, so curves can be reshaped and lines rescaled without pixelation.
* Imports layered PSD files so existing artwork opens with its layers, groups, and blend modes intact.
* Exports finished pieces to PSD, PNG, and TIFF at a chosen resolution for print or web delivery.
* Records pen pressure and tilt from Windows tablet drivers and maps them to stroke width, opacity, and texture.

## Why It's Useful

If you have ever zoomed into a line drawing to fix a wobble and found the edge turning into a staircase of pixels, the infinite canvas is the answer. Because strokes are stored as resolution-independent geometry rather than flat pixels, you can keep painting at a comfortable zoom and still export at print resolution later. That changes how you work: you stop worrying about canvas size up front and start with the drawing itself.

Comic and concept work tends to arrive in layers, with sketch, line art, flat color, and shading kept separate so each can be revised. Layer groups make that stack manageable, and the vector stroke tools mean a line that looked right at sketch stage can be cleaned up and reshaped rather than redrawn from scratch. Importing a PSD from a collaborator or a previous session keeps all of that structure in place.

The custom brush system matters most when a project has a specific look. Instead of fighting a fixed set of presets, you can tune a brush to match a reference, save it, and reuse it across pages so a comic or a series of concept sheets stays visually consistent.

## Getting Started

1. Download the Mischief Pro installer from the official Foundry page and run it, accepting the default install location unless you have a reason to change it.
2. Launch the program and, on first run, open Edit > Preferences > Tablet and confirm your pen tablet is detected and pressure is registering.
3. Create a new document with File > New, set a working size that matches your target output, and choose a resolution around 300 DPI for print work.
4. Pick a brush from the Brush panel, make a few test strokes on the canvas, and adjust Size and Opacity with the pen or the on-screen sliders until the feel is right.
5. Open the Layers panel, add a group for line art, and start sketching; save the file with File > Save As to confirm the native format is writing correctly.

## Common Tasks

**Clean up a sketch into finished line art.** Lower the opacity of the sketch layer, create a new vector stroke layer above it, and trace the lines with a hard brush. The vector strokes can be reshaped later with the edit tools if a curve needs adjustment.

**Import a PSD and keep painting on it.** Use File > Open, select the PSD, and confirm the layer import dialog keeps groups and blend modes. Once loaded, paint on new layers inside the existing groups so the original structure stays intact.

**Build a custom brush for a project.** Open the Brush panel, duplicate an existing brush, then adjust tip shape, spacing, and pressure curves in the brush editor. Save it with a project-specific name so it is easy to find later.

**Export a piece for print and for web.** Use File > Export, choose TIFF at 300 DPI for the print version, then export a second PNG at a smaller pixel size for sharing. The infinite canvas means both exports come from the same source file at full quality.

## FAQ

### Does Mischief Pro support pressure sensitivity from Wacom and other pen tablets?
Yes. It reads pressure and tilt through the standard Windows tablet driver stack, so Wacom, Huion, XP-Pen, and similar pen displays work once their drivers are installed. Pressure can be mapped to size, opacity, and texture in the brush settings.

### Can I open and edit Photoshop PSD files in Mischief Pro?
Layered PSD files can be imported with their layers, groups, and blend modes preserved, and artwork can be exported back to PSD. Very complex PSD features such as smart objects or adjustment layers may be flattened on import, so check the layer panel after opening.

### What is the infinite canvas actually good for?
It removes the need to decide on a final canvas size before you start drawing. You can sketch, zoom out to see the whole composition, and zoom in to refine details, then export at whatever resolution the final output needs without redrawing anything.

### Does the vector stroke tool replace raster painting?
No. Mischief Pro keeps both, and they are meant to be used together. Raster brushes handle painting, texture, and color, while vector strokes are best for line art and anything that needs to be reshaped or rescaled after it is drawn.

## Notes

Mischief Pro is a product of Foundry, and the names Mischief, Mischief Pro, and Foundry are trademarks of their respective owner. Windows is a trademark of Microsoft Corporation. Feature availability and system requirements may differ between releases; consult the official product documentation for the version you install.