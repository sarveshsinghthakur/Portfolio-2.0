# Portfolio 2.0 — React/TypeScript to Rust + WebAssembly migration

Source of truth for migration state.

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
