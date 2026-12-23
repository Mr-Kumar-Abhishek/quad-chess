# Software Development Life Cycle (SDLC) — Quad-Chess

## 1. Process Model
Quad-Chess follows an **Iterative & Incremental Agile SDLC** backed by strict Rust TDD, automated CI quality gates (tests, Clippy, `wasm32-unknown-unknown` release build), and automated deployment to a separate `gh-pages` branch.

## 2. System Architecture

```mermaid
flowchart LR
  UI["Mobile-Friendly SVG UI (web/)"] -->|"C-ABI FFI"| WASM["quad-chess-wasm (no_std cdylib)"]
  WASM --> CORE["quad-chess-core (160-sq Engine)"]
  UI <-->|"WebRTC DataChannel (PeerJS)"| PEERS["Blue / Yellow / Green Browsers"]
  UI -->|"URL ?moves=hex&seat=n"| LINK["Async Shareable Turn Link"]
```

## 3. SDLC Phases
1. **Requirements & Design (`docs/GDD.md`, `docs/AGILE-SPRINTS.md`):** 160-square cross geometry, 4-player turn/elimination rules, PvP invite link UX, mobile viewport requirements.
2. **Implementation (`crates/*`, `web/*`):** Zero-dependency `#![no_std]` Rust core + WASM C-ABI + responsive SVG frontend with `90°` seat rotation.
3. **Verification (TDD & CI):** 18+ automated unit tests covering geometry, 4-way rotation, all check types (Knight, Bishop, Rook, Queen, Pawn, promotion, pin, discovered, double, 3-way simultaneous, King adjacency, 4-player elimination), and WASM FFI.
4. **Deployment (`.github/workflows/pages.yml`):** Automated release `.wasm` compilation and deployment to `gh-pages`.
5. **Cost & Effort Tracking (`docs/COCOMO-2000-REPORT.md`):** Post-Architecture COCOMO II.2000 analysis.
