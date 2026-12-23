# Agile Sprints & Product Backlog — Quad-Chess

## 1. Product Epics
- **E1:** 160-Square 4-Player Cross Engine & Check TDD Suite (`quad-chess-core`)
- **E2:** Zero-Dependency Rust WASM C-ABI Layer (`quad-chess-wasm`)
- **E3:** Mobile-Friendly 4-Player SVG Frontend & PvP Link Multiplayer (`web/`)
- **E4:** GDD, SDLC, COCOMO II.2000, CI/CD & GitHub Pages

## 2. Sprint Execution Log

### Sprint 1 — 160-Square Engine & Check TDD Suite (13 pts)
- **US-1.1 (5 pts):** Implement 14×14 cross geometry (`160` valid squares) and 64-piece starting layout.
- **US-1.2 (5 pts):** Implement legal move generation, self-check filtering, Pawn promotion, and 4-player elimination.
- **US-1.3 (3 pts):** Implement 16 unit tests covering all check types (Knight, Bishop, Rook, Queen, Pawn, pin, discovered, double, 3-way simultaneous, King adjacency, elimination).

### Sprint 2 — Rust WASM C-ABI Bindings (5 pts)
- **US-2.1 (5 pts):** Implement `#![no_std]` C-ABI exports (`qc_*`) and 2 serialized FFI unit tests.

### Sprint 3 — Mobile-Friendly Frontend & 4-Player PvP Links (13 pts)
- **US-3.1 (5 pts):** Render 160-square cross SVG board with 4 distinct player palettes and `90°` seat rotation.
- **US-3.2 (5 pts):** Add **Create PvP Room** (invite links for Blue, Yellow, Green via PeerJS) and **Async Turn Link**.
- **US-3.3 (3 pts):** Add mobile responsive CSS (`viewport-fit=cover`, `44px` tap targets, sticky turn banner).

### Sprint 4 — Docs, COCOMO II.2000 & CI/CD (5 pts)
- **US-4.1 (3 pts):** Publish GDD, SDLC, Agile Sprints, and COCOMO II.2000 report with `web/docs.html` viewer.
- **US-4.2 (2 pts):** Configure `.github/workflows/ci.yml` (`>= 18` TDD test gate) and `.github/workflows/pages.yml` (`gh-pages`).

**Velocity:** 36 / 36 Story Points completed.
