---
title: "Nisaba Terminal Pane — portable-pty sketch"
status: idea-to-consider
created: 2026-07-02
tags: [nisaba, terminal, portable-pty, iced, rust]
---

# Nisaba Terminal Pane — a real shell inside the terminal

> **Idea:** embed a live shell pane *inside* Nisaba so you run commands, scripts (the Dawn Watcher, ephemeris queries, git, cargo) without leaving the app. Nisaba is a financial-astrology *terminal* — make it a real terminal too.

Reference: the "build your own AI terminal" video (`crynta/terax-ai`). **But that stack is Tauri + web-view + Xterm.js.** Nisaba is **native Rust + Iced (GPU)** — so we take the *concepts and the crate*, not the web architecture. The renderer is ours.

---

## The three pieces (same model, native impl)
1. **Shell** — `pwsh.exe` (PowerShell 7) or `bash` — the program that runs commands.
2. **PTY** — `portable-pty` (wezterm's crate; uses **ConPTY** on Windows). A two-way pipe to the shell. A background thread reads its output bytes.
3. **Renderer** — parse the ANSI/VT byte stream into a character grid, then paint it in an Iced widget. `vt100` does the parsing and hands you a ready cell grid.

```
Iced text input  ──write──▶  PTY master  ──▶  shell (pwsh/bash)
reader thread ──bytes──▶ vt100 parser ──grid──▶ Iced Message ──▶ view() repaint
```

## Crates
- `portable-pty` — the PTY (cross-platform, ConPTY on Windows). The load-bearing crate.
- `vt100` — ANSI/escape parser that maintains the screen as a rows×cols cell grid (each cell = char + fg/bg + attrs). The lazy path — it does the hard part. (`vte` is the DIY-parser path if you ever want full control.)
- `iced` — render the grid in a custom widget/canvas (JetBrains Mono, clay palette).
- `std::thread` + `std::sync::mpsc` (or an `iced::subscription`) to bridge the reader thread → UI.

## Skeleton (illustrative — not production)
```rust
// Cargo.toml:  portable-pty = "0.8"   vt100 = "0.15"   iced = "0.13"
use portable_pty::{native_pty_system, PtySize, CommandBuilder};
use std::io::{Read, Write};
use std::sync::mpsc;

struct TerminalPane {
    parser: vt100::Parser,         // holds the screen / cell grid
    writer: Box<dyn Write + Send>, // PTY master writer (send keystrokes)
    rx: mpsc::Receiver<Vec<u8>>,   // bytes from the reader thread
}

#[derive(Debug, Clone)]
enum Msg { Output(Vec<u8>), Input(String), Resize(u16, u16) }

impl TerminalPane {
    fn spawn(rows: u16, cols: u16) -> Self {
        let pty = native_pty_system()
            .openpty(PtySize { rows, cols, pixel_width: 0, pixel_height: 0 })
            .expect("openpty");

        // Windows: "pwsh.exe" (PowerShell 7) preferred over 5.1's "powershell.exe";
        // *nix: "bash". This is also why upgrading the shell matters (see note below).
        let cmd = CommandBuilder::new("pwsh.exe");
        let _child = pty.slave.spawn_command(cmd).expect("spawn shell");

        let mut reader = pty.master.try_clone_reader().expect("reader");
        let writer = pty.master.take_writer().expect("writer");

        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n) = reader.read(&mut buf) {
                if n == 0 { break; }
                if tx.send(buf[..n].to_vec()).is_err() { break; }
            }
        });

        Self { parser: vt100::Parser::new(rows, cols, 0), writer, rx }
    }

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Output(bytes) => self.parser.process(&bytes),          // updates the grid
            Msg::Input(s)      => { let _ = self.writer.write_all(s.as_bytes()); }
            Msg::Resize(r, c)  => self.parser.set_size(r, c),
        }
    }

    // view(): for cell in self.parser.screen().cells(): draw char + fg/bg/attrs
    // in an Iced canvas grid — JetBrains Mono, gold cursor, malachite = ok,
    // carnelian = error. vt100 already resolved the ANSI, so you just paint.
}
```
Bridge `rx` into Iced with a `subscription` that drains the channel and emits `Msg::Output`. `vt100::Parser::screen()` gives you the finished grid — you only paint cells. That's the whole trick; you never write an ANSI parser.

## Nisaba flavor
- **Prompt glyph** = the 8-pointed dingir star (SVG mark) or 𒀭 (self-hosted cuneiform font — never CDN).
- **Palette** = the "sunlit clay tablet" theme: alabaster bg, ink text, **gold** cursor, **malachite** success, **carnelian** error, **lapis** for paths/links. JetBrains Mono for the grid.
- **Dock** = a bottom pane (IDE-style) or a slide-in side pane next to the Universe Explorer.
- **First real use** = a "Run Dawn Watcher" button that pipes `nisaba_watcher.py` output into the pane — the overnight briefing, on demand, in-app.

## Scope note (start small)
v1 = spawn pwsh, render the `vt100` grid, one input line. Skip scrollback search, ligatures, true-color, splits until needed. `vt100` carries the ANSI weight → a usable v1 pane is a few hundred lines. This is the "Live Sky + Terminal" tile that also feeds the [Agentic-OS-Dashboard idea](./Agentic-OS-Dashboard-IDEA.md).

## Visual
See `terminal-pane-mockup.html` in this folder for the clay-themed look.
