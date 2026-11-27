# Design principles

How apps built from this template should read, feel and behave. [architecture.md](architecture.md) covers how the code fits together. This file and the three beside it cover what the user sees.

- [design/layout.md](design/layout.md): how to decide where things go. No layout is fixed, because it depends on what the app is for.
- [design/look.md](design/look.md): surfaces, colour, type and light and dark mode. These come with the template in `app/src/theme.rs`.
- [design/patterns.md](design/patterns.md): GPUI code for pieces that worked, ready to copy.

The look came out of several rounds of full redesigns of Embers, a project tracker. Changing only fonts and colours on a generic layout still looked machine made. What fixed it was working out how a person uses each screen and then letting the layout, shapes and colour follow from that. Embers then moved from Tauri to GPUI for sharper text, and from pages to Zed-style panels.

## Words

Name things for what they are. The app's name and icon can carry a theme, but labels, headings, buttons, messages and tray text can't. A project tracker called Embers has a Projects page and an Add button. It doesn't have an Embers page or a "Light it" button.

User-facing text follows the same writing rules as the docs: the `/humanizer` pass. That covers labels, hints, empty states, errors, tray text and any prompt sent to a model. In practice:

- Write the plain fact. Leave out staged contrasts ("not X but Y"), one-line closers, sales words, praise and filler.
- Use commas, colons or full stops instead of em or en dashes.
- Give a page a subtitle only when it tells the user something they would otherwise get wrong.
- Keep error text specific enough to act on: "API key can't contain spaces", not "Something went wrong".
- Labels are short and lowercase after the first word: "Last touched", "Every 7 days".
- Empty states say what to do next, in one line.

`app/tests/copy.rs` fails on dashes and stock AI words anywhere in `app/src/` or `crates/`. It only catches the obvious cases, so read new copy aloud before calling it done.

## Tone

Don't scold. Skip overdue counts, streaks that break, and lists sorted by neglect. Show what's active and what could come next.

Don't cheer either. "Nice!" and "Great job" tell the user nothing.

## Attention

The app shouldn't need attention while the user is doing the thing it tracks. One message after the fact beats a mode the user has to switch on first.

Infer context from what the user said and what changed recently. Don't ask them to select, focus or open something first so the app knows what they mean.

When the app infers a change, show it and wait for one click before saving it.

## Things that make an app look generated

Avoid these unless the app has a specific reason for one:

- Gradients, glows, glass blur and drop shadows on every card.
- Large rounded corners and pill shaped badges on everything.
- An accent colour used for decoration as well as meaning.
- Emoji or illustrations standing in for icons or empty states.
- A hero heading and subtitle at the top of every page.
- Dashboards of equal sized cards when one list would do.
- Copy and visuals that lean on the app's name ("Your embers are glowing").
