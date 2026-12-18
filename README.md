# Quad-Chess — 4-Player 160-Square Chess (Rust + WASM)

A **4-player 160-square chess** game built in zero-dependency `#![no_std]` **Rust** compiled to **WebAssembly**, featuring **PvP multiplayer via generated invite links** (live WebRTC P2P + async URL-encoded turn links), **mobile-friendly touch UI with 90° seat rotation**, and automated **GitHub Pages** deployment.

- **Play Live (GitHub Pages):** [https://mr-kumar-abhishek.github.io/quad-chess/](https://mr-kumar-abhishek.github.io/quad-chess/)
- **Documentation:**
  - [Game Design Document (GDD)](docs/GDD.md)
  - [Software Development Life Cycle (SDLC)](docs/SDLC.md)
  - [Agile Sprints & Backlog](docs/AGILE-SPRINTS.md)
  - [COCOMO II.2000 Cost & Effort Report](docs/COCOMO-2000-REPORT.md)

## Features
- **160-Square Cross Board (`14 × 14` minus 4 `3 × 3` corners):** Four wings (`Red`, `Blue`, `Yellow`, `Green`) with 64 starting pieces and clockwise turn rotation.
- **Complete 4-Player Chess Rules & TDD Suite:** Legal move generation, self-check filtering, auto-Queen Pawn promotion, checkmate player elimination, and 18+ unit tests covering every check scenario.
- **PvP via Generated Link:** Create a room to invite Blue, Yellow, and Green via live WebRTC P2P links, or share `?moves=<hex>` async turn links.
- **Mobile-Friendly UI:** Sticky turn banner, `44px` touch targets, `touch-action: manipulation`, and `↻ Rotate` 90° seat orientation.

## Build & Test

```bash
cargo test --workspace
cargo build -p quad-chess-wasm --target wasm32-unknown-unknown --release
```

## License
MIT — see [LICENSE](LICENSE).
