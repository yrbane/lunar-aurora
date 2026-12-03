# Changelog

All notable changes to Lunar Aurora are documented in this file.

The format is inspired by [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project follows [SemVer](https://semver.org/).

> **Reconstruction note**: this file was created on 2026-08-22 from the Git log, since no changelog existed at the time of the 1.0.0 to 1.2.0 releases. Dates reflect the commit that bumped `package.json` to the matching version — they do not necessarily represent a separate release date.

## 2.4.0 — 2026-12-03 · "Native HTML"

### Added
- **Accordion** component (`src/components/accordion.css`) built on `<details>` / `<summary>`: no JavaScript, exclusive panels through the `name` attribute, animated opening where the browser allows it.
- HTML-driven modal: `commandfor` + `command="show-modal"` to open, `<form method="dialog">` or `command="close"` to close, `closedby="any"` to close on backdrop click.
- End-to-end test in Chromium (`e2e_interactive`): native modal, JavaScript fallback, legacy attributes, exclusive accordion.

### Changed
- `src/js/modal.js` is now only a fallback for browsers without `commandfor` or `closedby`: a single document listener, no class to instantiate. The `data-open-modal` and `data-close-modal` attributes are still supported.
- Modal open and close animation in CSS only (`@starting-style`), page scroll lock through `:has()`: no more `is-open` or `la-modal-open` class, no more JavaScript delay.
- `src/theme-switcher.js` is an ES module; load it with `<script type="module">`. `window.LunarThemes` remains available.
- `docs/components/interactive.md` rewritten.

### Fixed
- The modal was transparent: `dialog.la-modal` cancelled the `.la-card` background. It now has its own surface (background, border, shadow, maximum width).
- The screenshot comparison between sources and bundle no longer depends on the page scripts.
- `src/aurora.js` failed to load: it imported a default export that `theme-switcher.js` did not provide. Tabs, modals and dismissible alerts of the example page therefore did not react.

### Removed
- `src/js/accordion.js` and the `.la-accordion-trigger` / `aria-expanded` markup: replaced by `<details>`.
- The `new Modal(element)`, `open()`, `close()` and `Modal.initAll()` API: use `dialog.showModal()` and `dialog.close()`.

## 2.3.0 — 2026-12-03 · "light-dark()"

### Changed
- Light and dark mode colors are written once with `light-dark(light, dark)`, in `tokens.css` and `themes/base.css`. Both copies of the dark mode (the `data-theme="dark"` attribute and the system preference) are gone; the bundle loses 1.5 KB.
- The mode is picked through `color-scheme`: the system one by default, `data-theme="light"` or `"dark"` to force it. Computed values of light and dark modes are identical to 2.2.0, checked in Chromium on 42 variables.
- **Browsers**: `light-dark()` raises the floor to Chrome/Edge 123, Firefox 120, Safari 17.5.
- Contrast preferences (`themes/preferences.css`) use `light-dark()`.
- Tint themes (`ocean`, `forest`, `sunset`, `lavender`): primary color and gradient written with `light-dark()`, same rendering.

### Fixed
- On a system in dark mode, the base dark colors overrode those of named themes: a light theme (`8bits`, `mono`, `win95`…) showed dark backgrounds, and a dark theme (`cyberpunk`…) lost its own surfaces. Each named theme now declares its mode (`color-scheme`) and renders the same whatever the system.
- A named dark theme shown on a light system now takes dark values for the variables it does not define (code, shadows, subtle borders) instead of light ones.
- `data-theme="light"` on a block inside a dark page really turns that block light; it used to have no effect.
- `data-theme="light"` and `"dark"` also drive native elements (fields, scrollbars).
- Reduced contrast (`prefers-contrast: less`): light colors no longer apply to a page forced to dark.

## 2.2.0 — 2026-12-03 · "À la carte"

### Added
- One file per theme in `src/themes/`: `base.css` (light, dark, system preference), 17 theme families, `preferences.css` (contrast, reduced motion).
- One file per component in `src/components/`: buttons, badges, forms, alerts, avatars, spinner, dividers, skeletons, attribute tooltip, theme switcher and light / dark toggle join the components that were already isolated.
- README: how to write your own entry with only the bricks you use.
- Tests: each index imports every module of its folder and nothing else, each module bundles on its own, an à la carte entry weighs less than a quarter of the full bundle.

### Changed
- `src/themes.css` and `src/components.css` are now indexes importing their modules; `aurora.css` only imports these indexes. Rule order is unchanged.
- `dist/aurora.min.css` loses 228 bytes: components share a single `@layer components` block instead of thirteen. Rules are identical, in the same order.
- `src/modal.css` becomes `src/components/modal.css`.

### Removed
- `src/themes/_dark-vars.css`, which was not imported anywhere.

## 2.1.0 — 2026-12-03 · "Embedded fonts"

### Added
- **Recursive** typeface shipped in `fonts/` (`src/fonts.css`): a single variable file for headings and code, going from sans to monospace through the `MONO` axis. New tokens `--la-font-display-settings` and `--la-font-mono-settings`.
- Optional module `src/emoji.css`: Noto Color Emoji in 11 slices loaded on demand. Without it, emojis remain the system ones. New token `--la-font-emoji`.
- Font licenses and provenance in `fonts/README.md` and `fonts/licenses/`.
- Tests: no remote `url()` in the sources or in `dist/`, every referenced font exists in the repository, example pages load nothing from a third party.

### Changed
- **Material Symbols Outlined** is served from `fonts/` instead of Google Fonts. The file goes from 3.5 MB down to 325 KB: only weight 400 is shipped (weights 100 to 700 are no longer available); `font-display` is now `block` so the icon name never shows while loading.
- Headings `.la-h1` to `.la-h6` use `--la-font-display` (Recursive).
- `--la-font-sans` no longer names Inter, which was never shipped: body text uses the system font.
- `--la-font-display` and `--la-font-mono` point to Recursive instead of Special Gothic Expanded One and JetBrains Mono, which were never shipped.
- Example pages: no more calls to Google Fonts, jsDelivr or unpkg; they load `dist/` and `src/` through relative paths.
- `dist/aurora.min.css` references fonts through `../fonts/…`: the `fonts/` folder must be deployed next to `dist/`.

### Removed
- The 24 Unsplash photos of the themes (`--la-hero-image`): they triggered a third-party request. The variable is still read by `blog.css`, falling back to the theme gradient; define it yourself with an image you host.

## 2.0.0 — 2026-11-30 · "Node-free"

### Breaking
- `dist/aurora.min.css` is no longer transpiled: CSS nesting and `@layer` ship as written and must be supported natively by the browser (Chrome/Edge 112+, Firefox 117+, Safari 16.5+). The file goes from 231 KB down to 144 KB.
- The Vite + PostCSS build is gone; the `npm run dev`, `build` and `preview` scripts no longer exist.

### Added
- `aurora` tool (`tools/aurora/`), written in Rust with the standard library only, no crates.
- `aurora css`: `@import` resolution (layers, `supports()`, media queries, nesting, cycle detection, `file:line:column` errors) and token-based minification, with no value rewriting.
- `aurora serve`: local static server to open the examples without Vite. It only listens on `127.0.0.1`, never serves hidden files and rejects any non-local `Host` header.
- `aurora css` safeguards: an imported file with unclosed blocks is rejected, a remote `@import` placed after local content is rejected, an output that would overwrite a source file is rejected.
- Tests: properties checked on every source file (same tokens before and after minification, idempotence), `dist/` up to date and within the size budget, Chromium screenshot comparison between sources and bundle.
- GitHub Actions CI: format, clippy, tests, build, "zero dependency" check.

### Changed
- `examples/index.html` loads the sources through relative paths.
- README: the `npm install lunar-aurora` command and the unpkg links, which did not work (package not published), are replaced with jsDelivr and self-hosting.
- `package-lock.json` regenerated after `npm audit fix`.

### Removed
- `vite.config.js`, `postcss.config.cjs` and the `vite`, `postcss`, `postcss-cli`, `postcss-import`, `postcss-preset-env`, `cssnano`, `autoprefixer` dependencies. Only VitePress remains, for the documentation.

## 1.2.2 — 2026-08-22 · "First conventions"

### Added
- `docs/GUIDELINES.md`: first set of project conventions (runtime dependencies, `npm audit` security audit, CSS cascade layers architecture), now referenced from the README.

## 1.2.1 — 2026-08-22 · "Project memory"

### Added
- Bilingual changelog (`CHANGELOG.md` / `CHANGELOG.en.md`) reconstructing the full history of previous versions.

## 1.2.0 — 2026-08-06

### Added
- Ten new CSS components: cards, stats (KPI tiles with trend), empty states, navigation (breadcrumb, pagination), user feedback (dismissible alerts/toasts, progress bars, switches), overlays (tooltips, `<details>`-based dropdowns).

## 1.1.0 — 2026-08-06

### Added
- Data table component (densities, striping, sticky header, sortable columns).

## 1.0.0 — 2025-12-06

First public release of the framework. This version bundled several months of development (December 2025 to April 2026) with no intermediate changelog.

### Added
- Framework core: OKLCH color-space design tokens, CSS cascade layers architecture (`@layer reset, tokens, themes, typography, layout, components, icons, utilities, animations`), CSS reset, fluid typography (`clamp()`).
- 30+ switchable themes via the `data-theme` attribute, including 10 retro/geek themes (8-bit, Bubble Bobble, Galaxian, Mario, Windows 95, BSOD...), with an interactive theme switcher and `localStorage` persistence.
- Standalone SVG icon system, replacing the Google Fonts / Material Icons dependency.
- CSS logical properties (`margin-inline-start`, `inset-inline-end`...) for native RTL support.
- Accessible headless JS components: Tabs (ARIA keyboard navigation), Accordions, Modals (native `<dialog>`), dismissible alerts/toasts.
- Extended utilities module (gap, transitions, hover, glassmorphism, "recipe" components).
- Vite + PostCSS build system (`postcss-preset-env`, `cssnano`) generating `dist/aurora.min.css`.
- VitePress documentation in `docs/`.
- Demo pages in `examples/`: landing, getting-started, components, documentation.
- Buttons and badges with extended variants and sizes.

### Fixed
- Theme switcher now consistently uses CSS variables across all pages instead of hardcoded values.
- Forced update of the "mooncat" halo on theme change.
- `gap` utility class naming aligned with the `la-` prefix.
- Dark mode variables inlined into `themes.css` (instead of an external import).
- Replaced `__dirname` (unavailable in ESM) in the Vite configuration.

### Changed
- Keyframe animation naming standardized with the `la-` prefix (e.g. `q-fade-in` → `la-fade-in`).
- Demo pages refactored to consume the Lunar Aurora framework instead of ad hoc CSS.
