# Vorrat

---
name: "Vorrat"
category: Brands
surface: web
colors:
  paper: "#f5f4f1"
  card: "#faf9f7"
  ink: "#171717"
  ink-2: "#595956"
  line: "#d9d7d4"
  covered: "#171717"
  soon: "#f3e3b4"
  alert: "#b83b30"
---

# Vorrat

> Category: Brands

> Surface: web

*Know if your household is ready for a crisis, and stay ready.*

Vorrat (German for "supplies") is a private, self-hosted app for household emergency preparedness. It tracks real stock batch by batch with expiry dates, plans supplies for N people over D days from official civil-protection advice, and runs offline on a small machine such as a Raspberry Pi. The interface is an instrument panel on warm paper: one framed readiness panel, quiet lists in soft rounded cards, Arimo for text and Roboto Mono for labels and controls, and colour only where something needs doing. Server-rendered, one stylesheet, two bundled fonts, WCAG 2.2 AA.

## Principles

- **An instrument, not an app.** The readiness panel is the one framed object on Home: a 2px Ink edge around the answer to "are we all right?". Everything below it is quieter.
- **Colour only where something needs doing.** The calm state is ink on paper. Signal Red marks what is expired or not covered; soft tints mark the gaps in the plan. Covered things stay Ink.
- **Words first.** Every status is said in words ("Expired", "3d ago", "Not yet covered"). Colour and the small status shapes only repeat it, so nothing relies on colour alone (WCAG 1.4.1).
- **Two voices of type.** Arimo, a plain grotesque, carries names, numbers and sentences. Roboto Mono carries labels, buttons, counts and navigation, like the printing on a panel. Mono labels may be uppercase; sentences never are.
- **Soft, not round.** Panels and cards have a 10px radius, buttons 4px, tags 2px. No shadows, no gradients.
- **Honest about limits.** Both fonts are bundled (Latin only, about 33 KB together) and served by Vorrat itself. Letters outside Latin fall back to the system face, so nothing breaks offline.

### Why these choices

- This design replaced the Bauhaus one (November 2026) in December 2026, picked by the maintainer from two new directions. It keeps the calm and the one-answer-per-screen order, softens the shapes, and moves the signal colours into words and tints.
- Signal Blue and the yellow triangle as text colours are gone: blue meant "covered", which is the calm state and needs no colour. The status shapes stay as a second cue on Stock and Plan.
- The focus ring is a 2px Ink outline at 2px offset (white in dark), which stands out from the 1px hairlines.

## Color Palette

| Role | Name | Hex | Usage |
| --- | --- | --- | --- |
| background | Paper | `#f5f4f1` | Page background and header (--bg). Dark: #141413. |
| surface | Card | `#faf9f7` | Panels, cards, bottom navigation and sidebar (--surface). Inputs and outline buttons are white (--raised). Dark: #1c1b19. |
| foreground | Ink | `#171717` | Text, the panel edge, the primary button (#111111, --accent) and the current-place bar. Text on Ink is #ffffff. Dark: #f2f0ec, primary #ffffff with #111111 on it. |
| muted | Ink 2 | `#595956` | Secondary text, meta lines, idle navigation (--ink-2). 6.4:1 on Paper. Dark: #a8a6a0. |
| border | Line | `#d9d7d4` | 1px hairlines: card edges, row separators, header and navigation edges (--line). Fields use Field #6b6a66. Dark: #33312d. |
| accent | Covered | `#171717` | Covered is calm, so it stays Ink: the circle shape and its word (--ok). |
| accent-secondary | Soon | `#f3e3b4` | Soon and low: the fill of the triangle shape (with an Ink edge) and the first gap tag (--yellow, --tint-a). Never text. Dark tag: #463c22. |
| accent-tertiary | Alert | `#b83b30` | Expired, not covered, destructive: the big readiness number when nothing is covered, "3d ago", the square shape, danger buttons (--crit). 5.2:1 on Paper. "Not yet covered" uses #9e4236 (--warn-ink). Dark: #ee756a and #e5938a. |

Gap tags cycle through three soft tints with Ink text: #f3e3b4, #f2c5c0, #f0d6d0 (dark #463c22, #4b2a27, #422b28). The "+6 more" tag is Band #e5e4e0 with a hairline edge.

## Typography
- **Text:** Arimo — weights 400 to 700 — fallbacks: -apple-system, BlinkMacSystemFont, Segoe UI, Roboto, sans-serif (One variable woff2, Latin subset, about 20 KB, SIL Open Font License, served from /static/arimo.woff2. Body 1rem/1.45; item names 700; the readiness number 2.375rem (2.875rem from 45em) at 700, letter-spacing -1.2px; page title and wordmark 1.5rem at 400, letter-spacing -1px; panel title 1.25rem at 400.)
- **Labels:** Roboto Mono — weight 400 — fallbacks: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace (One woff2, Latin subset, about 13 KB, SIL Open Font License, served from /static/roboto-mono.woff2. Section labels 0.875rem uppercase +.04em; buttons 0.8125rem uppercase +.02em; row buttons 0.75rem in sentence case; meta lines 0.8125rem; navigation 11px (13px uppercase in the sidebar); demo note 0.75rem; counts 1rem.)

Nothing is set below 0.75rem except the phone navigation labels, which sit beside an icon.

## Voice & Tone

- **Adjectives:** calm, plain, concrete, trustworthy, private, unalarmed
- **Tone:** A calm instrument panel, not an app that wants attention. Short, full sentences in active voice, no jargon, no exclamation marks. It informs and never frightens: no sirens, countdowns or red banners. It says what is true and what to do next, in words people read on a bad day, tired and one-handed. Numbers always carry units and "of" ("9 of 56 L", "3 of 14 days"); dates are human ("3 days ago", "12 Mar 2027"). Errors say what to fix, not what broke inside ("Enter a number, like 1.5.").

### Messaging pillars
- Emergency plan first: targets come from official civil-protection advice (BBK) and adapt to household size and days.
- Tracks real stock: batch by batch with expiry dates; use-up takes the batch that expires first.
- Private by design: one binary, one SQLite file on your own machine. No account, no telemetry, no cloud.
- Small and offline: runs on a Raspberry Pi, works without internet and without JavaScript.
- Earned engagement: useful every day (expiry, shopping), never streaks, badges or nagging.

### Vocabulary
- **Use:** Covered, Low, Expired 3 days ago, In 5 days, Missing 12 L, Ready for N of D days, Use first, Running low, Nothing needs attention., Add stock, Used up, Thrown away, Scan to add, Undo, household, stock, essentials
- **Avoid:** exclamation marks, Oops / Uh-oh, urgent alarmist wording ("Danger!", "Act now"), streaks, badges, rewards, jargon such as SKU or inventory unit, error codes in UI text, invented official numbers

## Imagery

- **Style:** Functional, not decorative: the household's own product photos, small inline SVG line icons, the status shapes, and day squares on the Plan page.
- **Subjects:** product thumbnails, scanned documents, 1.75px-stroke line icons: home, box, circle-plus, clipboard list, cart, medical case, people, location pin, gear.
- **Treatment:** Thumbnails are 42px with a 4px radius, object-fit cover; none without a photo. Icons are inline SVG, 24×24 viewBox, stroke currentColor, stroke-width 1.75, round caps. Status shapes are filled SVG at 0.8em: circle in Ink, triangle in Soon with an Ink edge, square in Alert. The camera scanner is the only black surface.
- **Avoid:** stock photography, hero illustrations, emoji as icons, icon fonts or CDNs, gradients, drop shadows, alarm imagery.

## Layout

- **Radius:** 10px panels and cards, 4px buttons, inputs and thumbnails, 2px tags, chips and day squares.
- **Border weight:** 2px Ink around the readiness panel, notices and outline buttons; 1px Line around cards, between rows, under the header and above the navigation; 1px Field on inputs; 2px Ink focus outline.
- **Spacing:** 4px base: 4, 8, 12, 16, 24, 32 px (--s1…--s6); the panel uses 18px gaps and 20px padding (28px 30px from 45em).

### Posture rules
- Every screen answers, in order: Are we all right? What needs doing? How do I do it?
- Home: the readiness panel (title and household on one line, the big "N of D days" with "Weakest essential" beside it, a hairline, "Not yet covered" with gap tags, then Scan to add and Scan to use up) and below it Expired, Use first and Running low, each a mono label with a count tag and a card of rows. One button per row: Thrown away is solid Ink, Used up is a soft grey button.
- Plan uses the same panel, with day squares and the plan settings inside it.
- Phone-first, one column at most 820px wide with 16px gutters and a fixed five-place bottom navigation (Home, Stock, Add, Plan, Shopping) on Card with a hairline above; the current place is Ink with a 2px bar on top. From 64em a 248px sidebar replaces it (Add stock as the one solid button; current item Band fill with a 2px Ink bar on the left); from 75em pages use .cols at 3:2.
- Every tap target is at least 48px (chips 40px). One solid button per group.
- Components: .panel (Card, 2px Ink, 10px radius); .card (Card, 1px Line, 10px radius, 16px side padding); .btn (white, 2px Ink, 4px, mono uppercase; .primary Ink fill; .small = 48px soft grey row button, .small.dark Ink fill; .danger Alert edge and text); .tags (2px-radius tints); h2 .tally (count tag on Band); .notice (Card, 2px Ink, 10px, role=status, optional Undo); demo and offline notes are a Band strip in mono.
- States: hover fills buttons a shade darker and underlines row titles; focus is a 2px Ink outline at 2px offset, never removed; the current place uses aria-current plus a bar.
- No motion beyond a 1px press on buttons. Notices stay until the next page so Undo can't vanish. Honour prefers-reduced-motion and forced-colors.
- Secondary information lives in native <details> disclosures.
- Don't: fonts from the internet, shadows, gradients, fading toasts, red full-screen banners, several solid buttons for one action, inline styles, emoji icons, exclamation marks, yellow text.
