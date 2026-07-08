<div align="center">
  <h1>DX-Ball 2: WASM Edition</h1>
  <p><strong>Exact technical clone of DX-Ball 2 built in Rust and compiled directly to WebAssembly</strong></p>

  [![Rust](https://img.shields.io/badge/rust-2021%20edition-orange.svg)](https://www.rust-lang.org/)
  [![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
  [![WASM](https://img.shields.io/badge/wasm-wasm--bindgen-blueviolet.svg)](https://rustwasm.github.io/wasm-pack/)
</div>

---

DX-Ball 2: WASM Edition is a browser-based implementation of the classic brick-breaker game. The core physics engine, collision detection, and rendering cycles are written in Rust and run as WebAssembly in the browser, while the UI, layout, input mapping, and dynamic audio synthesizer are implemented using vanilla HTML5, CSS, and JavaScript.

---

## Features

| Feature | Description |
|---|---|
| Gameplay Physics | High-fidelity elastic collisions between ball, paddle, and bricks. Deflection angles are computed dynamically based on the point of impact relative to the paddle center. |
| Classic Power-Ups | Ten letter-pill power-ups dropped by destroyed bricks, implementing Catch, Multi-Ball, Fireball, Through Ball, Widen/Shrink, Lasers, Shield, Extra Life, and Death modifiers. |
| Specular Brick Gradients | Dynamic 3D specular and linear shading rendered to HTML5 Canvas contexts from Rust to emulate glossy metallic textures. |
| Web Audio API Synth | Live dynamic sound synthesis (retro cues, menu loops) generated programmatically in the browser without static asset downloads. |
| Structured Levels | Level configurations parsed dynamically from a JSON data resource, supportable up to 100 levels across multiple packs. |
| High Score Scoreboard | Persistent score tracking stored in browser local storage and rendered on the client sidebar. |

---

## Architecture

```mermaid
graph TB
    subgraph Frontend ["Frontend (Browser)"]
        N_HTML["index.html<br/>UI panels, scoreboard, canvas wrapper"]
        N_CSS["style.css<br/>Cyberpunk neon styles, layouts"]
        N_JS["main.js<br/>WASM loader, tick handler, audio synthesizer"]
    end

    subgraph Bindings ["WebAssembly Bindings"]
        N_BINDGEN["wasm-bindgen / web-sys<br/>JS/Rust interop"]
    end

    subgraph Engine ["Engine (Rust)"]
        N_LIB["src/lib.rs<br/>Physics, collision detection, game state, render pipeline"]
    end

    subgraph Storage ["Storage & Assets"]
        N_JSON["levels.json<br/>Board sets & brick layouts"]
        N_LOCAL["LocalStorage<br/>High score persistence"]
    end

    N_HTML --> N_JS
    N_CSS --> N_HTML
    N_JSON --> N_JS --> N_BINDGEN
    N_BINDGEN --> N_LIB
    N_LIB --> N_BINDGEN
    N_BINDGEN --> N_HTML
    N_JS --> N_LOCAL

    style N_HTML fill:#3b82f6,stroke:#333,color:#fff
    style N_CSS fill:#3b82f6,stroke:#333,color:#fff
    style N_JS fill:#3b82f6,stroke:#333,color:#fff
    style N_BINDGEN fill:#10b981,stroke:#333,color:#fff
    style N_LIB fill:#f97316,stroke:#333,color:#fff
    style N_JSON fill:#ef4444,stroke:#333,color:#fff
    style N_LOCAL fill:#ef4444,stroke:#333,color:#fff
```

**Legend:**
🔵 Frontend · 🟢 WebAssembly Bindings · 🟠 Rust Engine · 🔴 Storage & Assets

---

## Project Layout

| File / Directory | Purpose |
|---|---|
| [src/lib.rs](file:///home/npiesco/dxball2/src/lib.rs) | Core Rust engine implementing state updates, game logic, brick layouts, canvas rendering calls, collision detection, and sound dispatch. |
| [index.html](file:///home/npiesco/dxball2/index.html) | Entry page structured with neon-styled HUD, active modifiers list, scoreboards, keyboard guide, and the game canvas. |
| [main.js](file:///home/npiesco/dxball2/main.js) | JavaScript bootstrap script that imports/instantiates the WASM module, manages tick updates, maps user input, and synthesizes audio. |
| [style.css](file:///home/npiesco/dxball2/style.css) | Vanilla CSS defining visual variables, neon glow text effects, flexbox structures, and keyboard key styling. |
| [levels.json](file:///home/npiesco/dxball2/levels.json) | Data resource containing level definitions (brick positions, types, and colors) for all board packs. |
| [package.json](file:///home/npiesco/dxball2/package.json) | Node package manifest listing dev dependencies (Vite) and scripts for building the WASM crate and running the server. |
| [vite.config.js](file:///home/npiesco/dxball2/vite.config.js) | Vite configuration specifying local development server settings (port 3000, autostart). |
| [serve.py](file:///home/npiesco/dxball2/serve.py) | Alternative lightweight static web server in Python defining proper WASM MIME headers. |

---

## Build and Run

### Option 1: Vite Development Server (Recommended)

1. Install dependencies:
   ```bash
   npm install
   ```

2. Compile the WASM library and run the dev server (automatically opens port 3000):
   ```bash
   npm run dev
   ```

3. Build production bundles:
   ```bash
   npm run build
   ```

### Option 2: Python Static Server

1. Compile the WASM engine manually to the `pkg` directory:
   ```bash
   wasm-pack build --target web --out-dir pkg
   ```

2. Serve using Python static server (port 8080):
   ```bash
   python3 serve.py
   ```

3. Open the browser to:
   ```
   http://localhost:8080
   ```

---

## Controls

* Move Paddle: Slide mouse left/right across the canvas, or use Left/Right arrow keys.
* Release Ball / Shoot Lasers: Left click inside the canvas, or press Spacebar.
* Select Menu Items: Move mouse inside the canvas and click on the Board Set buttons to start.

---

## License

MIT License - see [LICENSE](file:///home/npiesco/dxball2/LICENSE) for details.
