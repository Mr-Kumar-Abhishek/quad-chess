# Game Design Document (GDD) — Quad-Chess (4-Player 160-Square Chess)

## 1. High Concept
**Quad-Chess** is a 4-player turn-based chess variant played on a **160-square cross-shaped board** (`14 × 14` grid minus four `3 × 3` corner cutouts), implemented as a zero-dependency `#![no_std]` Rust engine compiled to WebAssembly (`wasm32-unknown-unknown`) and deployed on GitHub Pages with **generated PvP invite links** and **mobile-first responsive controls**.

## 2. Core Pillars
1. **Classic 4-Way Cross Geometry:** Four symmetric 8-file wings (`Red` South, `Blue` West, `Yellow` North, `Green` East) converge into a shared `8 × 8` central arena.
2. **Zero-Server PvP via Generated Link:** Click **Create PvP Room** to generate seat-locked WebRTC P2P invite URLs (`?room=QUAD-XXXX&seat=1|2|3`) for Blue, Yellow, and Green, or share compact hex-encoded **Async Turn Links** (`?moves=<hex>&seat=<0..3>`).
3. **Mobile-Friendly Ergonomics:** Sticky turn banner, `44px` tap targets, `touch-action: manipulation`, and automatic/manual `90°` seat rotation with upright glyphs.

## 3. Board Geometry & Rules
- **Playable Squares:** `160` (`14 × 14 = 196` minus `4 × 9 = 36` corner squares).
- **Starting Setup (64 Pieces):** Each player starts with 16 standard pieces along their outer wing (`R N B Q K B N R` + `8 Pawns`).
- **Turn Order:** `Red → Blue → Yellow → Green → Red` (clockwise, skipping eliminated players).
- **Pawns & Promotion:** Pawns advance 1 or 2 squares from their starting rank along their wing's forward axis (`Red: -row`, `Blue: +col`, `Yellow: +row`, `Green: -col`) and auto-promote to **Queen** upon reaching the far edge of the board.
- **Checkmate & Elimination:** A checkmated player is eliminated and their pieces are cleared; play continues among remaining players until one survivor wins.
