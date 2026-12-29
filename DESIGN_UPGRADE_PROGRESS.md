# Design Upgrade Progress — Portfolio 2.0 Ultra

Source of truth for the cinematic 3D upgrade of the Rust + WebAssembly portfolio.

**Stack:** Rust, Leptos 0.8 (CSR), WebAssembly, Trunk, Serde, Gloo-net, web-sys,
wasm-bindgen, CSS3. No React/Vite/TypeScript in the frontend.

**Rule:** all original content, assets and links are preserved. No invented data.

## Stage 1 — Audit (done)

- [x] Inspected Rust/Leptos architecture, components, data, CSS and build setup.
- [x] Confirmed all legacy React/TS files are already removed.
- [x] Mapped existing features: hero, navbar, opening sequence, play intro,
      profile selector, about, timeline, originals, top picks, skills,
      achievements, resume, LeetCode, contact, blog, modals, footer.
- [x] Mapped existing motion: tilt/magnetic pointer handler, hero parallax
      variables, reveal observer, watch progress, 2D particle canvas, cursor.

## Stage 2 — Design system (done)

- [x] Exact palette tokens (`#07070A`, `#101014`, `#15151B`, `#E5132B`,
      `#FF3D5A`, `#F4F1EC`, `#A7A6AD`, `#6D6C75`).
- [x] New depth/elevation, glass, border and shadow tokens.
- [x] Typography scale and mask/stagger animation utilities.
- [x] Ambient background layers, radial glows, film grain kept.
- [x] Focus-visible and reduced-motion rules extended to all new effects.

## Stage 3 — Hero (done)

- [x] Per-letter SARVESH entrance with shimmer.
- [x] Layered 3D parallax: atmosphere, particles, portrait, glass chips, copy.
- [x] Portrait mask reveal, perspective rotation, rim light, depth scaling.
- [x] Floating 3D objects: glass orb, rotating cube, orbital rings, glass panel.
- [x] Cursor-following spotlight.
- [x] WebGL ambient light background with CSS fallback.
- [x] Animated scroll indicator.

## Stage 4 — Reusable motion engine (done)

- [x] `animations/parallax.rs`: one rAF loop with smoothed tilt, magnetic,
      spotlight and hero pointer variables. Direct DOM writes (no rerenders).
- [x] `animations/cursor.rs`: cursor 2.0 with dot + trailing ring, spring
      interpolation, link/button/project/drag/close states, click feedback.
- [x] `animations/transitions.rs`: reveal observer, watch progress, active
      section, hero scroll, global scroll progress and animated counters.
- [x] `animations/webgl.rs`: shader background with visibility pause.
- [x] `animations/constellation.rs`: orbital 3D skill nodes + connection lines.

## Stage 5 — Projects (done)

- [x] Tilt cards use the shared 3D engine; mouse-following light and glare.
- [x] Layered card content (image zoom, floating title, stack depth, actions).
- [x] Modal: cinematic entrance, scroll lock, focus, Escape, prev/next
      navigation with arrow keys, related projects grid.
- [x] Original project data and GitHub links untouched.

## Stage 6 — Sections (done)

- [x] About: tilt portrait, layered glass cards, floating stack indicators,
      mouse lighting.
- [x] Skills: original category grid kept; added 3D constellation with drag
      rotation, orbital auto-motion, connection lines, hover/focus tooltips,
      category filter, depth scaling.
- [x] Timeline (Seasons): animated indicators, hover elevation, tilt cards.
- [x] Achievements / Certificates: 3D tilt, border highlight, details.
- [x] LeetCode: animated counters, circular stat, language bars, topic grid.
- [x] Resume, Play Intro and Opening sequence preserved and polished.

## Stage 7 — Scroll engine (done)

- [x] Global scroll progress bar.
- [x] Scroll-to-top button with visibility toggle.
- [x] Scroll-based hero parallax and fade.
- [x] Reveal transitions and sticky originals horizontal scroll.
- [x] No Leptos signal updates per scroll frame.

## Stage 8 — Micro-interactions (done)

- [x] Command palette (`Ctrl/Cmd + K`) with search, keyboard navigation,
      Enter, Escape and all requested commands.
- [x] Magnetic buttons, copy-email action with toast, form states, tooltips.
- [x] Navbar: active section, animated underline, command trigger.
- [x] Contact: focus states, loading state, success/error feedback.

## Stage 9 — Blog (done)

- [x] Cinematic article cards, reveals, tag chips, reading progress bar,
      typography and responsive layout. Content preserved.

## Stage 10 — Responsive + accessibility (done)

- [x] Desktop: full 3D, custom cursor, WebGL, mouse parallax.
- [x] Tablet: reduced intensity, touch rotation.
- [x] Mobile: no custom cursor, no WebGL/3D objects, light effects, no
      overflow.
- [x] Keyboard access for hover information (skill cards, constellation,
      command palette, modals).
- [x] `prefers-reduced-motion` respected.

## Stage 11 — Verification (done)

- [x] `cargo check --target wasm32-unknown-unknown` — passes with no warnings.
- [x] `trunk build --release` — succeeds (`dist/` production output).
- [x] Headless Chrome check at 1440 / 1024 / 390 (touch):
  - hero letters visible, WebGL active on desktop, hidden on mobile,
  - scroll progress bar + back-to-top toggle work,
  - constellation animates, filters dim the correct nodes, drag/keys wired,
  - command palette opens on Ctrl+K, lists 14 commands, filters, closes on Esc,
  - project modal next/previous (button + arrow key) works, Esc closes,
  - contact copy button present, blog reveals + progress bar work,
  - no nav or page overflow at 1440 / 1024 / 390, cursor hidden on touch,
  - no JavaScript errors.

## Notes

- Upgrade layer lives in `src/styles/upgrade.css` (loaded after `main.css`).
- New modules: `src/animations/webgl.rs`, `src/animations/constellation.rs`,
  `src/components/command_palette.rs`, `src/components/constellation.rs`
  (the original `skills.rs` UI moved into `constellation.rs`).
- `src/animations/cursor.rs` and `parallax.rs` were upgraded to one rAF loop
  with smoothed values; no Leptos signal updates happen on pointer frames.
- The contact form was not submitted again during verification; its Web3Forms
  request code is unchanged.

## Fix — blank opening screen (done)

- Symptom: with `trunk serve`, the page stayed black. Only the cursor ring was visible.
- Cause: `.page-enter` used a `pageIn` keyframe with `transform`. A transform makes
  `.page-enter` the containing block for its `position: fixed` children
  (`.opening` and `.profile-select`). Since `.page-enter` had zero height, both
  screens collapsed to 0 px and nothing showed. Earlier tests skipped the opening
  with `sessionStorage`, so they missed this.
- Fix: `pageIn` now animates opacity only (no transform) in `src/styles/upgrade.css`.
- Verified on debug and release builds: opening is full height, SKIP INTRO opens
  the profile selector, picking a profile opens Home, no JS errors.
