# Changelog

All notable changes to Lunar Aurora are documented in this file.

The format is inspired by [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project follows [SemVer](https://semver.org/).

> **Reconstruction note**: this file was created on 2026-08-22 from the Git log, since no changelog existed at the time of the 1.0.0 to 1.2.0 releases. Dates reflect the commit that bumped `package.json` to the matching version — they do not necessarily represent a separate release date.

## 2.8.0 — 2026-12-05 · "Contrast across all themes"

### Added
- Text colours `--la-primary-text`, `--la-secondary-text`, `--la-accent-text`, `--la-success-text`, `--la-warning-text`, `--la-error-text` and `--la-info-text`: the hue of the original colour, with a lightness bounded to stay readable on surfaces. A colour that is already readable is left untouched.
- Bounds `--la-ink-max` (0.45) and `--la-ink-min` (0.78), which a theme with mid-lightness surfaces tightens.
- Tinted backgrounds `--la-secondary-subtle`, `--la-success-subtle`, `--la-warning-subtle` and `--la-error-subtle`, in light and dark.
- The `e2e_contrast` test now measures every theme, at rest and on hover, under a light then a dark system: body and muted text, links, inline code, buttons, badges, tags, pagination. Themes are read from the stylesheet; hover is simulated by rewriting `:hover` into a class.

### Fixed
- The first run of the extended test found 2,142 contrasts under 4.5:1; none remain.
- Links, inline code, `outline`, `link` and `soft` buttons, badges, tags and the `.la-text-primary` to `.la-text-error` classes use the text colours.
- Hovered link in `.la-prose`: it took the dark primary colour, unreadable in dark mode (2.5:1).
- Current page of the pagination: hovering removed its background (1.1:1).
- Badges and `soft` buttons in dark mode: their background stayed light. Solid `secondary`, `success`, `warning` and `error` badges: their text is white or black depending on their background.
- Text on a coloured background: luminance is now that of the colour actually displayed, which fixes colours outside the sRGB gamut (`cyberpunk` theme: 4.48:1).
- `--la-text-muted`: 48% lightness in light and 68% in dark instead of 55% everywhere; value fixed in the `bsod-light`, `eco-dark`, `geek-dark`, `hacker`, `mario`, `mono-dark`, `web90`, `win95` and `win95-dark` themes.
- `lavender` theme: its surfaces are light and fixed, yet it followed the system dark mode, hence light text on a light background (1.1:1). It is now always light.
- A theme set on a single block (`<section data-theme="ocean">`) recomputes its derived colours, `--la-text-on-primary` included, instead of keeping the page's.

### Changed
- **Visible changes**: muted text has slightly more contrast; coloured text that was too pale is darkened in light mode and lightened in dark mode; the `muted` badge uses `--la-text-secondary`; hovering a badge or a tag moves its background towards its text colour instead of applying a fixed primary tint.

## 2.7.0 — 2026-12-03 · "Contrast"

### Fixed
- Contrast of the primary colour in the light theme: its lightness goes from 62% to 55%. A link or inline code in the primary colour reached 4.1:1 on a white background; it now reaches 5.2:1 (AA minimum: 4.5).
- Text of buttons, the solid badge and the current page of the pagination: it was white whatever the background, i.e. 3.2:1 on the primary colour in the dark theme, and under 3:1 on `secondary` and `success` buttons.

### Changed
- `--la-text-on-primary` is no longer a fixed white: it is white or black depending on the luminance of `--la-primary`, including a primary colour redefined by a theme.
- The text of a solid `.la-btn` is computed the same way from its actual background, hover and variants included. **Visible change**: in the dark theme the primary button has black text, as do `secondary`, `success`, `accent` and `warning` buttons in both themes.

### Added
- End-to-end test `e2e_contrast`: measures in Chromium the contrast of links, inline code, buttons, the solid badge and the pagination, in light and dark.

## 2.6.0 — 2026-12-03 · "Site address"

### Added
- `site_url` variable in templates: the site address given by `url` in `site.conf`, always ending with `/`. A page's `url` variable is still its path within the site.

## 2.5.0 — 2026-12-03 · "404 page and JSON"

### Added
- `aurora serve` answers unknown addresses with the `404.html` page of the served directory, with status 404, like a static host. Without that page, the answer is still the `404 Not Found` text.
- `json` filter in templates: `{{ name | json }}` escapes a variable for a JSON string inside a `<script>` (JSON-LD structured data); `<`, `>` and `&` are written as `\uXXXX`. An unknown filter is an error.

## 2.4.0 — 2026-12-03 · "Site configuration"

### Added
- `aurora site` reads `<src>/site.conf`: each `key: value` line becomes a variable shared by all pages, which a page header can override. A new site is described in a single file.
- With `url: https://example.org` in `site.conf`, every page gets the `canonical` variable and a `sitemap.xml` is written. `sitemap: false` in a page header excludes it; a hand-written `pages/sitemap.xml` takes precedence.
- `template: true` in the header of a Markdown page: its `{{ variables }}` are replaced before conversion. Without this key, the body of a Markdown page is still copied as is.
- The `pages/.well-known/` directory is copied (for `security.txt`), while other hidden files remain ignored.

## 2.3.0 — 2026-12-03 · "Check"

### Added
- `aurora check <dir>` command: checks the pages of a built site, still without any crate. Each problem is reported as `file:line: message`, and the command fails if there is any.
- Links and resources: every local `href` and `src` leads to an existing file (relative paths, absolute from the site root, directories with `index.html`), every `#id` anchor to an element of the target page.
- No third party: script, stylesheet, image or frame loaded from another site. Ordinary outgoing links remain allowed.
- Basics of every page: `<html lang>`, `<meta charset>`, `<meta name="viewport">`, non-empty `<title>`; `alt` attribute on every image; no duplicate `id`.
- Tests: the built documentation and the example pages of the repository pass the check.

### Fixed
- Example pages: the "Features" link of `docs.html` and `getting-started.html` pointed to an anchor missing from `index.html`; it now leads to `landing.html#features`. The demo links of `components.html` pointed to a `#composants` anchor that did not exist.

## 2.2.0 — 2026-12-03 · "Site generator"

### Added
- `aurora site <src> -o <out>` command: static site generator, still without any crate. Markdown and HTML pages in `pages/`, layouts in `layouts/`, partials in `partials/`, any other file copied as is.
- Templates: `{{ name }}` (escaped variable), `{{ content }}`, `{{> partial }}`, literal `\{{`; variables `title`, `content`, `url` and `root` (relative prefix to the site root).
- `key: value` page header between two `---` lines: `title`, `layout` (`none` to go without) and free variables.
- Links from a Markdown page to other `.md` pages point to their `.html` version.
- Errors positioned as `file:line`: unknown variable, missing layout or partial, partial including itself, unclosed `{{`, malformed header, two sources for the same page, output directory placed inside the sources.
- The repository documentation has its layout, menu and stylesheet (`docs/layouts/`, `docs/partials/`, `docs/pages/docs.css`), and a new home page.

### Changed
- The documentation is built by `aurora site docs -o site`. Its pages move from `docs/` to `docs/pages/`.
- Getting started guide: the npm and unpkg installation, which did not work, is replaced by the git submodule and jsDelivr.
- `package.json` is now only an identity card: no more scripts or `devDependencies`.

### Fixed
- Markdown: the anchor of a heading containing `&` or `<` no longer includes the entity name (`clair-amp-sombre` becomes `clair-sombre`).

### Removed
- VitePress, Vue and `package-lock.json`: no npm package remains in the repository. The `npm run docs:dev`, `docs:build` and `docs:preview` scripts are gone.

## 2.1.0 — 2026-12-03 · "Markdown"

### Added
- Markdown → HTML converter in the `aurora` tool (`tools/aurora/src/markdown.rs`), still without any crate. First brick of the site generator that will replace VitePress; it is not wired to a command yet.
- Supported: headings with anchors (duplicates numbered), paragraphs, fenced code blocks with their language, nested bulleted and numbered lists, blockquotes, rules, tables, HTML blocks copied as is, bold, italic, inline code, links, images, autolinks.
- Tests: 27 cases, including the conversion of the whole component documentation and the absence of panic on truncated documents.

## 2.0.0 — 2026-12-03 · "Node-free, third-party-free"

Full overhaul: no Node to build, no request to any third party, a framework split into modules and built on native CSS and HTML.

### Breaking
- **Browsers**: Chrome/Edge 123, Firefox 120, Safari 17.5 at least. `dist/aurora.min.css` is no longer transpiled: CSS nesting, `@layer` and `light-dark()` ship as written. The file goes from 231 KB to 144 KB.
- The Vite + PostCSS build is removed; the `npm run dev`, `build` and `preview` scripts no longer exist.
- `dist/aurora.min.css` references fonts through `../fonts/…`: the `fonts/` folder must be deployed next to `dist/`.
- **Material Symbols Outlined** ships in weight 400 only (weights 100 to 700 are no longer available).
- Fonts: `--la-font-display` and `--la-font-mono` point to Recursive; `--la-font-sans` uses the system font (Inter, Special Gothic Expanded One and JetBrains Mono were never shipped).
- The 24 Unsplash theme photos (`--la-hero-image`) are removed. The variable is still read by `blog.css`, falling back to the theme gradient; define it yourself with an image you host.
- Accordion: `src/js/accordion.js` and the `.la-accordion-trigger` / `aria-expanded` markup are replaced by `<details>`.
- Modal: the `new Modal(element)`, `open()`, `close()` and `Modal.initAll()` API is gone; use `dialog.showModal()` and `dialog.close()`. No more `is-open` or `la-modal-open` classes.
- `src/theme-switcher.js` is an ES module; load it with `<script type="module">`. `window.LunarThemes` remains available.
- `src/modal.css` becomes `src/components/modal.css`.

### Added
- `aurora` tool (`tools/aurora/`), written in Rust with the standard library only, no crate at all.
- `aurora css`: `@import` resolution (layers, `supports()`, media queries, nesting, cycle detection, errors positioned as `file:line:column`) and token-based minification, without rewriting values. Safeguards: imported file with unclosed blocks rejected, remote `@import` placed after local content rejected, output that would overwrite a source file rejected.
- `aurora serve`: local static server to open the examples. It only listens on `127.0.0.1`, serves no hidden file and rejects any non-local `Host` header.
- Embedded **Recursive** font (`fonts/`, `src/fonts.css`): a single variable file for headings and code, from sans to monospace through the `MONO` axis. New tokens `--la-font-display-settings` and `--la-font-mono-settings`.
- Optional `src/emoji.css` module: Noto Color Emoji in 11 slices loaded on demand. Without it, emojis stay those of the system. New token `--la-font-emoji`.
- Font licenses and provenance in `fonts/README.md` and `fonts/licenses/`.
- **À la carte**: one file per theme in `src/themes/` and one file per component in `src/components/`, to build your own entry with only the bricks you use (see the README).
- **Accordion** component (`src/components/accordion.css`) built on `<details>` / `<summary>`: no JavaScript, exclusive panels through the `name` attribute, animated opening where the browser allows it.
- HTML-driven modal: `commandfor` + `command="show-modal"` to open, `<form method="dialog">` or `command="close"` to close, `closedby="any"` to close on backdrop click.
- Tests: identical tokens before and after minification, idempotence, `dist/` up to date and under the size budget, no remote `url()`, every referenced font present in the repository, example pages loading nothing from a third party, complete module indexes, every module compiling on its own; in Chromium, screenshot comparison between sources and bundle, native modal and accordion.
- GitHub Actions continuous integration: format, clippy, tests, build, "zero dependency" check.

### Changed
- Light and dark colours are written once with `light-dark(light, dark)`. The mode follows `color-scheme`: the system's by default, `data-theme="light"` or `"dark"` to force it, on the page or on a single block.
- **Material Symbols Outlined** is served from `fonts/` instead of Google Fonts; the file goes from 3.5 MB to 325 KB, and `font-display` becomes `block` so the icon name never shows while loading.
- Headings `.la-h1` to `.la-h6` use `--la-font-display` (Recursive).
- `src/themes.css` and `src/components.css` become indexes importing their modules; rule order is unchanged.
- `src/js/modal.js` is now only a fallback for browsers without `commandfor` or `closedby`. The `data-open-modal` and `data-close-modal` attributes are still supported.
- Modal animation in CSS only (`@starting-style`), page scroll lock through `:has()`.
- Example pages: no more calls to Google Fonts, jsDelivr or unpkg; they load `dist/` and `src/` through relative paths.
- README: the `npm install lunar-aurora` command and the unpkg links, which did not work (package never published), are replaced by jsDelivr and self-hosting. `docs/components/interactive.md` rewritten.

### Fixed
- On a dark-mode system, the base dark colours overrode those of named themes: a light theme (`8bits`, `mono`, `win95`…) rendered with dark backgrounds, and a dark theme (`cyberpunk`…) lost its own surfaces. Every named theme now declares its mode and renders the same whatever the system.
- `data-theme="light"` on a block of a dark page really turns that block light, and `data-theme` also drives native elements (fields, scrollbars).
- Reduced contrast (`prefers-contrast: less`): light colours no longer apply to a page forced to dark.
- `src/aurora.js` failed to load: it imported a default export that `theme-switcher.js` did not provide. Tabs, modals and dismissible alerts therefore did not react.
- The modal was transparent: `dialog.la-modal` cancelled the `.la-card` background. It now has its own surface (background, border, shadow, maximum width).

### Removed
- `vite.config.js`, `postcss.config.cjs` and the `vite`, `postcss`, `postcss-cli`, `postcss-import`, `postcss-preset-env`, `cssnano`, `autoprefixer` dependencies. Only VitePress remains, for the documentation.
- `src/themes/_dark-vars.css`, which was imported nowhere.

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
