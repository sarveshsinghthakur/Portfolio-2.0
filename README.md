# Sarvesh Singh Portfolio 2.0

Personal portfolio built with **Rust + WebAssembly** (Leptos, Trunk, Serde,
Gloo-net) and hand-written CSS.

## Stack

- Rust (stable) compiled to `wasm32-unknown-unknown`
- [Leptos 0.8](https://leptos.dev/) client-side rendering (no server)
- [Trunk](https://trunkrs.dev/) for build, asset pipeline and dev server
- Serde / `serde_json` for all content (`src/data/*.json`)
- Gloo-net for the Web3Forms contact request
- `web-sys` / `wasm-bindgen` for DOM, canvas, IntersectionObserver and animation
- CSS3 in `src/styles/main.css` (dark cinematic black/crimson design, responsive)

## Structure

```
Cargo.toml                 Rust crate (lib portfolio_lib + bin portfolio)
Trunk.toml                 Trunk build/serve config (dist/, port 8080)
index.html                 Trunk entry, meta tags, fonts, gtag
src/main.rs                WASM entry -> mount_to_body(App)
src/app.rs                 App state, stages, routing, modals, toast, scroll lock
src/data/mod.rs            Typed structs + loaders (compile-time include_str!)
src/data/portfolio.json    Series + classic content extracted from the old app
src/data/leetcode.json     Live LeetCode snapshot (refreshed hourly)
src/animations/            Custom cursor, parallax/magnetic/tilt, particles, scroll, reveals
src/components/            Navbar, hero, about, seasons, originals, picks, skills,
                           achievements, resume sheet/modal, leetcode, contact/CTA,
                           footer, opening sequence, profile selector, play intro, modal
src/pages/                 home, blog, not_found
src/styles/main.css        All styling, keyframes and reduced-motion rules
public/                    Assets, PDFs, favicon, robots.txt, placeholder, _redirects
tools/                     Rust LeetCode snapshot updater (native binary)
.github/workflows/         Hourly LeetCode snapshot workflow
MIGRATION_PROGRESS.md      Migration log and validation results
```

The repository contains only Rust/WASM frontend sources, JSON content, CSS and
static assets. The original React/Vite/TypeScript files and Node scripts were
removed after validation.

## Development

Requirements: Rust stable, the `wasm32-unknown-unknown` target, and Trunk.

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk          # or use the bundled tools/bin/trunk.exe on Windows
trunk serve                  # http://127.0.0.1:8080, live reload
```

Windows note: if your active Rust host toolchain is `x86_64-pc-windows-gnu`
without a MinGW `dlltool.exe`, use the MSVC host toolchain instead:

```sh
rustup target add wasm32-unknown-unknown --toolchain stable-x86_64-pc-windows-msvc
RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-msvc tools/bin/trunk.exe serve
```

## Build

```sh
trunk build --release        # writes the static site to dist/
```

Release profile: `opt-level = "z"`, LTO, one codegen unit, `panic = "abort"`,
`strip = true`. Trunk's `wasm-opt` step is turned off (`data-wasm-opt="0"` in
`index.html`) because the cached Binaryen 131 binary rejects WASM produced by
Rust 1.101; the Rust release profile already shrinks the binary. If you have a
newer `wasm-opt`, set `data-wasm-opt="z"` again.

## Refresh the LeetCode snapshot

```sh
cargo run --release --manifest-path tools/Cargo.toml
```

The tool queries the public LeetCode GraphQL profile for `LEETCODE_USERNAME`
(default `sarvesh8882589477`) and writes `src/data/leetcode.json` while keeping
the existing `focusTags`. Optional overrides: `LEETCODE_USERNAME`,
`LEETCODE_OUTPUT`. If the live snapshot is missing or invalid, the app falls
back to the classic snapshot in `portfolio.json`.

`.github/workflows/update-leetcode.yml` runs this tool hourly and commits
`src/data/leetcode.json` when it changes.

## Deployment

The output in `dist/` is fully static (HTML, JS glue, WASM, CSS, assets, PDFs,
`robots.txt`, `_redirects`). Deploy it to any static host with SPA fallback:

- **Netlify** (production: <https://sarveshsingh09.netlify.app>): configured by
  `netlify.toml` at the repo root — build command `bash scripts/netlify-build.sh`,
  publish directory `dist`. The build script installs Rust stable and the
  `wasm32-unknown-unknown` target if missing, installs the **pinned Trunk
  0.22.3**, runs `trunk build --release` and fails the build if
  `dist/index.html` is not produced. The site is Git-connected to this
  repository and builds automatically on pushes to `main`; pull requests get a
  Deploy Preview. `netlify.toml` also declares the SPA fallback
  (`/* → /index.html 200`), immutable cache headers for the content-hashed
  `.wasm`/`.js`/`.css`, and `public/_redirects` is copied into `dist/` as a
  second fallback.
- **Other hosts**: serve `dist/` and rewrite unknown non-asset paths to
  `index.html`. Client routing maps `/` to Home, `/blog` to Blog, and every
  other path to the 404 page.

Local one-shot production build (same steps as Netlify):

```sh
bash scripts/netlify-build.sh   # or: trunk build --release
```

## Features

- Opening title sequence with skip/Enter/Esc and profile selection (4 viewer
  profiles, persisted in sessionStorage)
- Hero with portrait, particles, scroll/pointer parallax, magnetic buttons
- About, My Journey seasons/episodes, pinned horizontal Originals rail, Top
  Picks, Skills tabs with evidence, Top Moments, The Full Story resume sheet
- Project modal, resume modal (PDF iframe / mobile sheet), intro highlight reel
- LeetCode stats section, Web3Forms contact form, final CTA, footer
- Blog page (`/blog`), 404 page, custom cursor, scroll reveals, watch progress
- Reduced-motion support and listener/observer cleanup on unmount
