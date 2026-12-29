# Portfolio 2.0 — React/TypeScript to Rust + WebAssembly migration

Source of truth for migration state.

**STATUS: COMPLETE** — merged to `main` (`34ee308`, PR #3) and live in
production at <https://sarveshsingh09.netlify.app> (Netlify deploy `6b33f0bd`,
state `ready`). Previous production version preserved at tag
`backup/pre-rust-migration` (`f7b00d8`).

## Phase 1 — Repository audit (done)

- Original entry: `src/main.tsx` mounts `src/App.tsx` (the "Series" cinematic edition).
- A second, unmounted implementation in `src/pages/` (`Index`, `Blog`,
  `NotFound`), `src/components/` (Contact, LeetCode, SiteShell, ...) and
  `src/data/portfolio.ts` held unique content that is kept:
  - the Blog route and all 3 complete blog posts,
  - the Web3Forms contact form (access key `61eec48d-90b9-489b-a580-04d0e323ddab`),
  - the classic project catalogue (21 items) and classic skills/experience/education data,
  - classic LeetCode profile fields (focus tags, fallback snapshot).
- Data extracted unmodified to `src/data/portfolio.json` (series + classic) and
  `src/data/leetcode.json` (live snapshot + classic focus tags).
- Original React/TypeScript files and Node scripts were removed after the
  Rust build passed validation. Only Rust/WASM sources, JSON data, CSS and
  static assets remain.

## Phase 2 — Rust foundation (done)

- [x] `Cargo.toml` (Leptos 0.8 CSR, Serde, Gloo-net, web-sys, wasm-bindgen, send_wrapper)
- [x] `Trunk.toml`, `rust-toolchain.toml`, `index.html` (Trunk entry + copied assets)
- [x] `src/main.rs`, `src/lib.rs`, `src/app.rs`, `src/data/mod.rs`, `src/styles/main.css`
- [x] Release profile: opt-level "z", LTO, 1 codegen unit, panic=abort, strip
- [x] `public/_redirects` for SPA routes on Netlify

## Phase 3 — Data migration (done)

- [x] Typed Rust structs + Serde for every field in `portfolio.json` and `leetcode.json`
- [x] Central loaders (`src/data/mod.rs`, compile-time `include_str!`)
- [x] No content removed: 16 series projects, 21 classic projects, 25
      certifications, 6 achievements, 5 seasons, 7 series roles, 6 skill
      categories, 3 blog posts, both LeetCode snapshots
- [x] `SeriesData` and nested structs parse camelCase JSON (fixed during validation)

## Phase 4 — Core UI (done)

- [x] Navbar (desktop/mobile, profile menu, scroll active state)
- [x] Hero (portrait, chips, atmosphere, CTAs, scroll/pointer parallax)
- [x] Continue Exploring rail
- [x] About
- [x] My Journey (Seasons + Episodes)
- [x] Originals (pinned horizontal scroll on desktop, rail on touch/reduced motion)
- [x] Top Picks
- [x] Skills (category tabs + evidence on hover/tap)
- [x] Top Moments (achievements + certifications rail)
- [x] The Full Story (resume sheet, view/download)
- [x] LeetCode stats section (live snapshot, fallback to classic snapshot)
- [x] Contact (Web3Forms form via Gloo-net, contact cards, socials)
- [x] Final CTA + footer (replay opening, watch again)
- [x] Blog page (`/blog`) and NotFound page

## Phase 5 — Advanced features (done)

- [x] Opening sequence (6 beats, Skip / Enter / Esc; PLAY unlocks after last beat)
- [x] Profile selector + sessionStorage persistence + toast on switch + section order change
- [x] Project modal (art, metrics, contribution, stack, features, more originals)
- [x] Resume modal (PDF iframe on desktop, resume sheet + PDF link on phones)
- [x] Play Intro highlight reel (zoom phase, progress bars, pause/prev/next, keys)
- [x] Custom cursor (desktop only, labels, reduced-motion off)
- [x] Magnetic buttons and 3D tilt (direct DOM updates, no rerenders per frame)
- [x] Canvas particles (paused off-screen)
- [x] Smooth scrolling (native smooth scroll + scroll lock tied to overlay state)
- [x] Reduced-motion support
- [x] Rust LeetCode updater (`tools/`) + hourly GitHub Actions workflow

## Phase 6 — Optimization (done, with one limitation)

- [x] Direct DOM animation for cursor, parallax, magnetic, tilt, scroll progress
- [x] IntersectionObserver reveals and off-screen particle pause
- [x] Lazy image loading, fixed image dimensions/aspect ratios
- [x] `prefers-reduced-motion` disables grain/streak/particles/cursor/reveal motion
- [x] Release profile tuning (opt-level "z", LTO, panic=abort, strip)
- [ ] **wasm-opt not applied**: Trunk's cached `wasm-opt` (Binaryen 131) fails
      validation on WASM from Rust 1.101 / LLVM 23. `data-wasm-opt="0"` is set;
      the release binary is already LTO + stripped. Re-enable `data-wasm-opt="z"`
      with a newer `wasm-opt`.

## Phase 7 — Validation (results)

Environment: Windows, Rust 1.101.0, Trunk 0.22.3 (`tools/bin/trunk.exe`),
Node 24, Chrome 159 headless. The machine's default Rust host is
`x86_64-pc-windows-gnu` without `dlltool.exe`, so local commands used the
MSVC host: `RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-msvc` (with
`wasm32-unknown-unknown` added to that toolchain). `rust-toolchain.toml` stays
portable (`channel = "stable"` + wasm target).

- [x] `cargo check --target wasm32-unknown-unknown` — passes (no warnings).
- [x] `trunk build` (debug) — success.
- [x] `trunk build --release` — success. Output in `dist/`:
      WASM ~995 KB (≈370 KB gzip), JS glue ~53 KB, CSS ~102 KB, plus
      `index.html`, `_redirects`, favicon, robots.txt, PDFs, `placeholder.svg`
      and `assets/`.
- [x] HTTP check on the built site: `/`, CSS, JS, WASM, resume PDF,
      `assets/me.jpeg` return 200. `/blog` returns 404 on a plain file server
      (no fallback) and 200 when the SPA fallback is served (as Netlify does
      with `_redirects`).
- [x] Headless Chrome end-to-end pass (1440×900 and 390×844, custom SPA
      fallback server):
  - opening beats reach `beat1..beat6`; SKIP INTRO opens the profile selector
    with 4 profiles; picking Sarvesh renders 11 sections and 16 project cards;
  - project modal opens with data ("CodeForge AI") and closing removes it and
    releases the scroll lock;
  - resume modal opens with the PDF iframe and closes cleanly;
  - Play Intro opens, shows progress/slide, Esc closes it and releases the lock;
  - switching to "Recruiter" via the nav profile menu reorders sections
    (story, moments, skills, originals, about, journey, picks, leetcode) and
    shows the toast;
  - `/blog` renders the heading and 3 blog posts; unknown path renders the 404 page;
  - mobile viewport has no horizontal overflow (390 = 390), nav height 64 px,
    mobile toggle present;
  - no runtime exceptions, no console errors. One `net::ERR_ABORTED` request
    was recorded (navigation/iframe abort, benign).
- [x] Screenshots reviewed: opening, profile selector, hero/home, Top Picks,
      Skills, Top Moments, The Full Story, LeetCode, resume modal, intro reel,
      project modal, home bottom (contact/footer), mobile home, blog.
- [x] LeetCode tool: `cargo check --manifest-path tools/Cargo.toml` passes;
      ran against the live API to `target/leetcode-test.json` — returned live
      profile data and preserved `focusTags`. `src/data/leetcode.json` itself
      was not overwritten by that test.
- [x] Workflow `.github/workflows/update-leetcode.yml` updated to Rust and
      `src/data/leetcode.json`; README updated to the Rust/Trunk workflow.
- [x] Legacy cleanup: deleted unused React/Vite/TypeScript sources, Node
      scripts, TypeScript configs, lockfiles, `package.json` and unused
      `src/assets` copies. Re-checked `cargo check` and `trunk build --release`
      after deletion.

### Fixes found during validation

- `SeriesData` lacked `#[serde(rename_all = "camelCase")]`, so viewer profiles,
  top picks, skills, section meta and intro slides were empty. Fixed; all
  camelCase structs now parse correctly.
- Closing overlays left the page stuck in `scroll-locked` because unmount
  cleanup did not run as expected. Scroll lock is now driven by an `App`-level
  effect from `project` / `resume_open` / `playing` with an idempotent
  `set_scroll_locked(bool)`.
- Project metric grid used fixed 5 columns and left empty cells for 2–3 metric
  projects; it now uses `auto-fit` so cells fill the row.
- Resume sheet contact line now separates email and phone with a dot.

### Not verified / left for the owner

- Contact form submission to the external Web3Forms service was not sent.
- wasm-opt size pass is off (see Phase 6).
- Real-device/Safari/Firefox feel: cursor, magnetic/tilt, pinned horizontal
  scroll, mobile menu interaction, intro reel timing, reduced-motion visuals.

## Phase 8 — Netlify build configuration (done)

- [x] `netlify.toml` (root): `command = "bash scripts/netlify-build.sh"`,
      `publish = "dist"`, SPA fallback `/* → /index.html 200`, immutable cache
      headers for hashed `.wasm`/`.js`/`.css`, `nosniff` + referrer headers.
- [x] `scripts/netlify-build.sh`: `set -euo pipefail`; installs Rust stable
      (rustup, minimal profile) when missing; `rustup target add
      wasm32-unknown-unknown`; installs **pinned Trunk 0.22.3** from the
      GitHub release tarball with a `cargo install trunk --version 0.22.3
      --locked` fallback; runs `trunk build --release`; asserts
      `dist/index.html` exists; non-zero exit on any failure. LF line endings,
      `bash -n` clean.
- [x] `Trunk.toml` pins `dist` as the output directory; `index.html`
      `copy-file`/`copy-dir` hooks bring PDFs, `assets/`, favicon, robots.txt,
      `placeholder.svg` and `_redirects` into the deploy.
- [x] No Next.js/Vite/npm build config remains (verified: no `package.json`,
      no `vite.config.*`, no `tsconfig.*` tracked).

## Phase 9 — Local verification (done, re-run after Netlify config)

- [x] `cargo check --target wasm32-unknown-unknown` — passes (exit 0).
- [x] `trunk build --release` — passes (exit 0), `dist/` regenerated.
- [x] HTTP smoke test (SPA-fallback server, 13 endpoints): `/`, `/blog`,
      unknown route, JS glue, WASM (1 130 190 B), CSS, both resume PDFs,
      `assets/me.jpeg`, favicon, robots.txt, `_redirects`, placeholder — all
      **200**; `/blog` and unknown paths return `index.html`.
- [x] Credential scan over the staged diff (Netlify token, GitHub tokens,
      private keys, `sk-` patterns) — **no matches**.

## Phase 10 — GitHub (done)

- Local repo initialized (was not a git repo), remote `origin` =
  `https://github.com/sarveshsinghthakur/Portfolio-2.0.git`, fetched with
  `--prune`; `gh` CLI already authenticated as `sarveshsinghthakur`
  (`repo` + `workflow` scopes) and configured as the git credential helper.
- Remote audit via Composio MCP: owner `sarveshsinghthakur`, repo
  `Portfolio-2.0`, default branch `main`, admin + push permissions, 3 branches
  (`main`, 2 stale `*-patch-*` branches left untouched), latest commit
  `f7b00d8` (hourly LeetCode bot).
- Backup tag **`backup/pre-rust-migration` → `f7b00d8`** created locally and
  pushed — the previous production React build stays recoverable.
- Migration branch **`rust-migration`** created from `origin/main`, whole
  tree staged in one commit (189 added / 115 deleted / 4 modified, 309 files),
  `scripts/netlify-build.sh` marked executable, commit `cb82372`.
- Pushed `rust-migration` + tag. **PR #3**
  (`feat: migrate portfolio frontend to Rust and WebAssembly`) created via
  Composio MCP against `main` — 1 commit, 309 files, `mergeable: clean`.
- PR #3 **merged** (merge commit `34ee308`); `rust-migration` is an ancestor
  of `main`. No force pushes, no destructive git commands were used.

## Phase 11 — Netlify discovery, preview, production (done)

Site discovery from the account (9 sites; portfolio identified by matching the
GitHub `homepage` field, **not guessed**):

| Field | Value |
|---|---|
| Site name | `sarveshsingh09` |
| Site ID | `623d6e71-6816-4a52-bd93-0ee8ea088777` |
| Production URL | <https://sarveshsingh09.netlify.app> |
| Custom domains | none (default `*.netlify.app` only) |
| Git connection | `sarveshsinghthakur/Portfolio-2.0`, branch `main`, provider `github` |
| Previous build command | `bun run build` (UI) → superseded by repo `netlify.toml` |
| Previous publish dir | `dist` (unchanged) |
| Env vars | none |
| Previous deploys | last 15 all `ready`, each traceable to a LeetCode bot commit |

Site ID, domain, Git connection and settings were left untouched — no site was
created, deleted or re-connected.

- [x] **Deploy Preview**: PR #3 triggered `deploy-preview-3` automatically
      (`6b33ed6b…`, commit `cb82372`) → state **ready**. The presence of
      `portfolio-*.wasm` in the preview proves `netlify.toml` overrode the UI
      `bun run build` command.
- [x] Preview checks: `/`, `/blog`, unknown route, both PDFs, `assets/me.jpeg`,
      favicon, robots, placeholder and the hashed CSS/JS/WASM all **200**;
      headless Chrome (1440×900) rendered the Leptos app (`.app`, opening
      beats, portrait, PLAY, SKIP INTRO) with **no console errors** — only a
      benign Chrome INFO about `integrity` on preload.
- [x] **Production**: merge to `main` triggered deploy `6b33f0bd…` at commit
      `34ee308` → state **ready**. <https://sarveshsingh09.netlify.app> now
      serves the WASM build (`portfolio-34669cf4…_bg.wasm`,
      `portfolio-c9655a7d…js`, `main-f2f292…css`), `/blog` + unknown routes
      fall back to `index.html`, PDFs/images/favicon/robots all 200, **no
      legacy React bundle markers** in the HTML, headless Chrome render clean.
- [x] Previous production deploy remains on the Netlify deploy list and the
      `backup/pre-rust-migration` tag restores the old source — rollback path
      verified.

## Phase 12 — Cleanup (done)

- [x] No React/TypeScript/Vite/Node rendering code remains; remaining
      `react`/`vite`/`typescript` string matches are content (skill labels,
      icon names) or this log.
- [x] `.github/workflows/update-leetcode.yml` runs the Rust updater against
      `src/data/leetcode.json` hourly; automation preserved and still active.
- [x] `README.md` documents the Rust/Trunk workflow, the Netlify build script
      and the production URL.
- [x] Backup branch/tag retained; `rust-migration` retained.
- [ ] Repo hygiene note: `tools/bin/trunk.exe` (~32 MB, vendored Windows Trunk
      build used by the local MSVC-host workflow) is tracked. Harmless but
      optional to drop if smaller clones are wanted.
