<h1 align="center">Vmd - Live Markdown Preview Editor for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-3fb950?style=flat&labelColor=555" alt="Release 2026"></p>
​
<p align="center"><i>Vmd - markdown editor, live preview, keyboard-driven editing, Windows app</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Vmd on Windows, reference page banner" width="100%"></p>

<h2 align="center">One-Click Setup</h2>

<p align="center">
  <a href="https://goeljoaquin.github.io/vmd/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Vmd

Vmd is a Windows desktop code editor built around Markdown, from the Vmd project. It renders your document in a live preview pane as you type, and the editing model is driven from the keyboard.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 1.5 GHz | Quad-core 2.5 GHz or faster |
| RAM | 2 GB | 8 GB |
| GPU | DirectX 11 capable | DirectX 12 capable |
| Storage | 200 MB free | 500 MB free |
| Markdown files | Single file up to 1 MB | Project folder with multiple .md files |

## Recipes

### Recipe 1: Open a folder and start writing

Load a working directory so your notes and assets sit side by side.

1. Launch Vmd and press `Ctrl+K` to open the command palette.
2. Type `Open Folder` and select it.
3. Pick your project directory in the folder dialog and click Select Folder.
4. Create a new file with `Ctrl+N` and save it as `notes.md`.

**Gotcha:** Unsaved buffers prompt on folder switch, so confirm or cancel before the old folder closes.

### Recipe 2: Split the editor and pin the live preview

Keep source and rendered output visible together while you edit.

1. Open a `.md` file in the editor pane.
2. Press `Ctrl+\` to split the view into editor and preview.
3. Drag the divider to set the preview width you want.
4. Toggle preview focus with `Ctrl+Shift+V` when you need to scroll it.

**Gotcha:** Preview refresh pauses while the editor has unsaved changes in some builds, so save with `Ctrl+S` to force a re-render.

### Recipe 3: Insert a fenced code block with syntax highlighting

Add a highlighted snippet to your document without breaking the render.

1. Place the cursor where the block should go.
2. Type three backticks and the language name, for example ` ```python `.
3. Paste your code and close the fence with three backticks.
4. Check the preview pane to confirm the language is highlighted.

**Gotcha:** An unclosed fence swallows the rest of the document into one block, so verify the closing backticks.

### Recipe 4: Preview a table before committing it

Draft a Markdown table and confirm the columns line up in the preview.

1. Type the header row with pipes, then the separator row of dashes.
2. Add each data row on its own line.
3. Save the file and watch the preview rebuild the table.
4. Adjust column widths in the separator row if a cell wraps oddly.

**Gotcha:** A missing pipe in the separator row drops the whole table to plain text in the preview.

### Recipe 5: Export the rendered document to HTML
​
Produce a standalone HTML file from the current Markdown source.

1. Open the Markdown file you want to export.
2. Open the command palette with `Ctrl+K`.
3. Run `Export as HTML`.
4. Choose the output path in the save dialog and click Save.

**Gotcha:** Local image paths are not rewritten into the exported HTML, so relative links may break when the file moves.

### Recipe 6: Search across a Markdown project

Find a term across every `.md` file in the open folder.

1. Press `Ctrl+Shift+F` to open project search.
2. Type the term and press Enter.
3. Click a result to jump to that line in the editor.
4. Use the match case toggle to narrow results when needed.

**Gotcha:** Search skips files excluded by your ignore settings, so add a path back if a result seems missing.

## FAQ

### Does Vmd render the preview without saving the file first?

The preview updates on a short typing delay for the active buffer. Saving with `Ctrl+S` guarantees a full re-render, which is useful after large pastes.

### Can I reassign keyboard shortcuts in Vmd?

Yes. Open the keybindings file from the command palette and edit the JSON entries. Changes apply on save, and conflicts are flagged in the editor.

### Which Markdown extensions does the preview support?

The preview handles standard CommonMark plus tables, task lists, and fenced code blocks. Extension toggles live in the settings file.

### Does Vmd handle very large Markdown files?

Files in the low megabytes open, but preview refresh slows as the document grows. Split long documents into smaller files inside a folder for smoother editing.

## Notes

Vmd is a product of the Vmd project. Windows is a trademark of Microsoft Corporation. Markdown is a syntax created by John Gruber. Other product and company names mentioned here belong to their respective owners.

<!-- m:3ad1537c07 -->

