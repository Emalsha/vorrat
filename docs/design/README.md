# Vorrat design system

This folder holds the Vorrat design system as exported from
[Open Design](https://github.com/nexu-io/open-design). It describes the brand:
colours, type, voice, imagery and layout. `docs/ui-guideline.md` says how
the interface applies it, and `static/app.css` is the only place the values
live in the app.

## What is here

| Path | What it is |
|---|---|
| `DESIGN.md` | The design system itself and the source of truth: principles, palette, type, voice, imagery, layout and posture rules. |
| `brand.json` | The Open Design project file `DESIGN.md` is generated from. It says the same as `DESIGN.md`; import it into Open Design to keep editing the brand there. |
| `system/seed.json`, `system/theme.json` | The seed (colours, fonts, radius, control height, line width) as Open Design stores it. |
| `system/BRAND-SYSTEM.md` | Open Design's notes on the files it generates. |

Left out of the export on purpose: the derived tokens
(`system/tokens.*.json`, `system/variables*.css`, see below); the component showcase
(`system/kit.html`, `system/kit.dark.html`), because it is drawn with the
derived tokens below and shows shadows, dashed buttons and colours Vorrat
doesn't use; the generic marketing pieces
(`system/artifacts/`: landing page with pricing, deck, poster, email,
newsletter, form) and the gallery `system/index.html`, because Vorrat has no
marketing site; `SKILLS.md`, a generic how-to whose palette table disagrees
with `DESIGN.md`; `logos/`, copies of `static/icon-*.png`; and
`system/scripts/apply-design-tokens.mjs`, which would overwrite a stylesheet
with the derived tokens.

## Don't use derived `--brand-*` tokens

Open Design derives about 200 tokens per theme (`--brand-*`) from the seed
with a generic algorithm. They don't match `DESIGN.md` or the app, and the
last set failed WCAG 2.2 AA in several places (a 3.1:1 dark primary, a
2.7:1 primary on its own background). They are not kept here. If a new
export brings them back, leave them out, and never copy a `variables.css`
into `static/`. `DESIGN.md` and the tokens in `static/app.css` are what the
app follows.

## How the design maps onto the app

| `DESIGN.md` | `static/app.css` | Light | Dark |
|---|---|---|---|
| Paper (background, header) | `--bg` | `#f5f4f1` | `#141413` |
| Card (panels, cards, navigation) | `--surface` | `#faf9f7` | `#1c1b19` |
| White (inputs, outline buttons) | `--raised` | `#ffffff` | `#1c1b19` |
| Ink (text, panel edge) | `--ink` | `#171717` | `#f2f0ec` |
| Primary button, current-place bar | `--accent` | `#111111` | `#ffffff` |
| Text on the primary button | `--accent-ink` | `#ffffff` | `#111111` |
| Ink 2 (muted) | `--ink-2` | `#595956` | `#a8a6a0` |
| Line (hairlines) | `--line` | `#d9d7d4` | `#33312d` |
| Field (input edges) | `--field` | `#6b6a66` | `#8a8984` |
| Band (demo note, count tags, empty bar) | `--band`, `--track` | `#e5e4e0` | `#242320` / `#2e2d29` |
| Soft button fill and its hover | `--accent-soft` / `--accent-hover` | `#e5e4e0` / `#d8d6d0` | `#2e2d29` / `#3b3934` |
| Covered (calm, stays Ink) | `--ok` | `#171717` | `#f2f0ec` |
| Soon (triangle fill, first gap tag) | `--yellow` | `#f3e3b4` | `#f3e3b4` |
| Alert (expired, not covered, destructive) | `--crit` | `#b83b30` | `#ee756a` |
| "Not yet covered" label | `--warn-ink` | `#9e4236` | `#e5938a` |
| Gap tag tints | `--tint-a` / `--tint-b` / `--tint-c` | `#f3e3b4` / `#f2c5c0` / `#f0d6d0` | `#463c22` / `#4b2a27` / `#422b28` |
| Focus outline | `--focus` | `#111111` | `#ffffff` |
| Demo and offline band | `--banner` / `--banner-ink` | `#e5e4e0` / `#171717` | `#242320` / `#f2f0ec` |
| Spacing 4, 8, 12, 16, 24, 32 px | `--s1` … `--s6` | | |
| Panel edge 2 px, hairlines 1 px | `--rule` / `--hair` | | |
| Radius 10 / 4 / 2 px | `--r-panel` / `--r-btn` / `--r-chip` | | |
| Tap targets 48 / 40 px, rows 56 px | `--target` / `--target-sm` / `--row` | | |
| Type 0.75 / 0.8125 / 1.25 / 1.5 / 2.375 rem | `--t-xs` / `--t-sm` / `--t-lg` / `--t-title` / `--t-xl` | | |
| Text face (Arimo, bundled) | `--font`, `--display` | | |
| Label face (Roboto Mono, bundled) | `--mono` | | |

Arimo (`static/fonts/arimo.woff2`, weights 400 to 700, about 20 KB) and
Roboto Mono (`static/fonts/roboto-mono.woff2`, weight 400, about 13 KB) are
bundled, Latin subset only, under the SIL Open Font License, which is next to
each as `Arimo-OFL.txt` and `RobotoMono-OFL.txt`. They are served from
`/static/` and never loaded from the internet. Letters outside Latin fall back
to the system face.

`cargo test --test ui` checks that the colours in the front matter of
`DESIGN.md` equal the light tokens in `static/app.css`, and that every token
pair meets WCAG 2.2 AA in both themes.

## Updating the design

A change can start in either place. Whichever it is, `DESIGN.md`,
`brand.json`, `static/app.css` and this mapping table change together in one
pull request, and `cargo test --test ui` checks that they agree.

### From Open Design

1. Change the brand in Open Design and export the design system as a zip.
2. Unzip it into a new, empty folder outside the repository.
3. Compare it with this folder, for example
   `diff -ru docs/design <export>`, and read what changed in `DESIGN.md`.
4. Copy the files listed in "What is here" over the ones in this folder.
   Leave out the same files as before.
5. Change the matching tokens in `static/app.css`, light and dark, and this
   mapping table. If `DESIGN.md` names a new value, add a token for it
   instead of writing the value in a rule.
6. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and
   `cargo test`. The `ui` tests fail if `DESIGN.md` and the tokens disagree or
   a colour pair drops below AA. Fix the colour in Open Design rather than
   lowering a contrast minimum.
7. Update `docs/ui-guideline.md` if a rule changed, look at the pages in
   English and German, light and dark, at phone and desktop width, and open
   a pull request with screenshots.

### From the repository

The Bauhaus design and the instrument-panel design that replaced it both
started here, not in Open Design. For a change like that:

1. Change the tokens in `static/app.css`, light and dark, and the templates.
2. Write the new values and rules into `DESIGN.md` (front matter, palette,
   typography, layout, posture rules) and the same into `brand.json`
   (`seed`, `colors`, `typography`, `imagery`, `layout`). Keep this mapping
   table and `docs/ui-guideline.md` in step.
3. Run the checks in step 6 above, and open a pull request with screenshots.
4. After it is merged, import `brand.json` into Open Design so the next
   export starts from the same brand.
