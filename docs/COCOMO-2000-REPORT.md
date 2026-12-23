# COCOMO II.2000 Post-Architecture Cost & Effort Report — Quad-Chess

## 1. Executive Summary
- **Project:** Quad-Chess (`Mr-Kumar-Abhishek/quad-chess`) — 4-Player 160-Square Chess in `#![no_std]` Rust + WebAssembly with WebRTC/Async-Link PvP
- **Model:** COCOMO II.2000 Post-Architecture (`A = 2.94`, `B = 0.91`, `C = 3.67`, `D = 0.28`)
- **Measured Codebase Size:** **1,432 SLOC** (**1.432 KSLOC**; `1,697` raw lines)
- **Nominal Effort ($PM_{\text{nominal}}$):** **4.35 Person-Months**
- **Adjusted Effort ($PM_{\text{adjusted}}$):** **2.27 Person-Months**
- **Development Schedule ($TDEV$):** **4.75 Months**
- **Average Staffing:** **0.48 FTE**
- **Estimated Cost (at $10,000 / PM):** **$22,685**

---

## 2. Measured Source Lines of Code (SLOC)

| File | Raw Lines | Logical SLOC | Role |
|---|---:|---:|---|
| `crates/quad-chess-core/src/lib.rs` | 10 | 7 | Core crate exports |
| `crates/quad-chess-core/src/board.rs` | 186 | 130 | 160-square cross board geometry |
| `crates/quad-chess-core/src/engine.rs` | 567 | 483 | 4-player rules, move gen, check/checkmate, 13 TDD tests |
| `crates/quad-chess-wasm/src/lib.rs` | 219 | 159 | no_std WASM C-ABI bindings & 2 TDD tests |
| `web/index.html` | 98 | 93 | Mobile-friendly HTML5 shell & 4-player PvP controls |
| `web/style.css` | 163 | 142 | Responsive layout & touch styles |
| `web/app.js` | 316 | 286 | 160-square SVG board, WASM bridge, PeerJS P2P, turn links |
| `web/docs.html` | 54 | 54 | In-app engineering documentation viewer |
| `.github/workflows/ci.yml` | 30 | 28 | Rust test, TDD count gate, Clippy, WASM CI |
| `.github/workflows/pages.yml` | 54 | 50 | GitHub Pages WASM & docs deployment |
| **Total** | **1,697** | **1,432** | **1.432 KSLOC** |

---

## 3. Scale Factors & Effort Multipliers

- **Scale Factors:** `PREC=3.72`, `FLEX=3.04`, `RESL=4.24`, `TEAM=2.19`, `PMAT=4.68` → $\sum SF_j = 17.87$, $E = 1.0887$
- **Effort Adjustment Factor (17 Drivers, `CPLX=1.17`, `ACAP=0.85`, `PCAP=0.88`, `LTEX=0.91`, `TOOL=0.90`, `SITE=0.93`, `DATA=0.90`, `PVOL=0.87`):** $\text{EAF} = 0.5219$

---

## 4. Lifecycle Phase Distribution

| Lifecycle Phase | Effort Share | Effort (PM) | Schedule Share | Duration (Months) |
|---|---:|---:|---:|---:|
| **Inception** (GDD, 14×14 cross geometry, backlog) | 6% | 0.14 | 12.5% | 0.59 |
| **Elaboration** (Core engine, WASM ABI) | 24% | 0.54 | 37.5% | 1.78 |
| **Construction** (SVG board, PeerJS PvP, TDD checks, mobile UI) | 58% | 1.32 | 37.5% | 1.78 |
| **Transition** (CI/CD, `gh-pages`, live verification) | 12% | 0.27 | 12.5% | 0.59 |
| **Total** | **100%** | **2.27** | **100%** | **4.75** |

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **6** attributed AI session(s) and enriched via `gh` for `Mr-Kumar-Abhishek/quad-chess`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`Mr-Kumar-Abhishek/quad-chess`](https://github.com/Mr-Kumar-Abhishek/quad-chess) (Public, `29 KB` on GitHub) |
| **Primary Language (`gh`)** | `Rust` |
| **Attributed AI Sessions** | **6** |
| **Deduplicated Brain Data** | **0.13 MB** (`138.2 KB`) |
| **Raw Brain On-Disk Footprint** | 0.39 MB (`397.8 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **7,212** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `0.09 KB/SLOC` (`4.7 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `4.77x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$10,319** (`8,77,150 INR`, `0.92 PM`) |
| **Brain-Weighted Pro LLM Allocation (0.16% share)** | **$1** (`48 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 113.6 KB | 0.11 MB | 82.2% |
| Steps, Tasks & Messages | 22.8 KB | 0.02 MB | 16.5% |
| Scratch Scripts (`scratch/`) | 1.0 KB | 0.00 MB | 0.7% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 0.9 KB | 0.00 MB | 0.6% |

<!-- END_BRAIN_DATA_ADDENDUM -->
