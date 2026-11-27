# Look

The template ships this look in `app/src/theme.rs`. Views use its constants only, so an app can change a value in one place. Change the values if the app needs to, but keep the rules below unless there's a reason not to.

## Surfaces

The window has three kinds of surface, named after Herdr's canvas, chrome and background:

- The page (`page`) is the centre pane, where the work is.
- Side panels, the tab bar and the status bar use `chrome`.
- Rows and tiles inside the page use `surface`.

1px lines (`border`) separate the panels and bars from the page. The active tab takes the page colour, so it reads as part of the pane below it.

Rows inside the page that can be clicked, such as settings or list items, sit 2px apart (`GAP`) so the page shows through between them. There are no shadows, and corners are 2px.

In dark mode, chrome is the darkest (`#101114`), then the page (`#131518`), then surfaces (`#17191d`), so rows lift slightly off the pane. Hover is `#242629` and raised is `#2c2e31`. Light mode keeps the same order of nesting with white rows (`#ffffff`) on an off-white page (`#fafaf9`), framed by a warmer grey chrome (`#f1f1ee`).

A selected row in a panel uses `surface_raised`; hover uses `surface_hover`.

## Colour

Dark mode is Herdr's graphite theme and light mode is its paper theme. Everything is a neutral grey except two colours, and each has exactly one meaning:

| Field    | Dark              | Light             | Meaning                                                         |
| -------- | ----------------- | ----------------- | --------------------------------------------------------------- |
| `accent` | `#96b2d7` blue    | `#1f62d0` blue    | Shown but not saved yet, and the one button that saves it       |
| `signal` | `#d97757` orange  | `#c4623f` orange  | A data highlight. In Embers, how recently a project was touched |

If a colour appears, the user can learn what it means. An accent that also decorates headings and icons stops meaning anything. `danger` exists for errors and should stay rare.

The signal is the orange of Herdr's usage strip. It's the only warm hue on screen, so the thing worth spotting first stands out. Embers first used a cyan signal, then a brighter orange on blue grey surfaces.

Contrast rules, checked with the WCAG formula and noted beside each colour in `theme.rs`:

- Text is at least 4.5:1 against both `surface` and `chrome`, including the faintest (`text_3`).
- Graphics that carry meaning, such as meter segments, are at least 3:1.
- Text on an accent fill uses `on_accent`, which flips between dark and light with the scheme.

Herdr's paper `danger` (`#c93c2c`) came to 4.45:1 on chrome, so the template uses `#c73c2c`, a shade darker.

Before Herdr's themes, the template used Steel (dark) and Wells (light), blue grey schemes with a lavender accent. They were picked over navy, slate, petrol and indigo darks and paper, sky, ink and lilac lights (that paper was the template's own, not Herdr's). All passed contrast and are worth trying again for a new app.

## Type

Geist for almost everything, and JetBrains Mono where every character counts. They're Herdr's default fonts. Both are embedded from `assets/fonts`, so text looks the same on every machine.

Weight separates the app's own text from what the user wrote, so one family is enough:

| Constant | Weight | Used for                                      |
| -------- | ------ | --------------------------------------------- |
| `LABEL`  | 300    | Labels, counts, times, headings over sections |
| `TEXT`   | 400    | The user's own words, and body text           |
| `MEDIUM` | 500    | Buttons, panel headings, item titles          |
| `STRONG` | 600    | Page and group titles                         |

JetBrains Mono goes on key hints (`Enter`, `Esc`), durations (`13h 45m`), big numbers, tags and timestamps: text that's scanned or compared. An earlier version set every label in mono; one family with weights replaced it, and mono came back only for these.

Sizes run 11.5, 13, 15 and 26px. Most of the interface is 13 and 15. Use 26 for a number the user should read from across the room, not for headings.

Fonts tried and dropped, in case a new app suits one better: Newsreader with Fragment Mono (a notebook feel), Atkinson Hyperlegible (most readable, slightly odd), Barlow (signage), Sora with Martian Mono (wide and slightly space age), Quicksand with Overpass Mono (soft and round, but thin at small sizes), and IBM Plex Sans with Lilex (Zed's defaults), which looked too corporate here.

## Light and dark

Dark is the default. Light applies when the system theme is light; `Workspace` watches the window's appearance and swaps `DARK` for `LIGHT`. When adding a colour, add both values and check both contrasts.

## Motion

Keep it to state changes, such as a hover fill. Nothing animates on load, and nothing moves that the user is about to click.
