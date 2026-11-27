# Layout

There's no standard layout. A tracker you glance at between other things, a monitor left open on a second screen and a settings-heavy utility each need a different shape. This page sets out how to decide, using Embers as the worked example. The template starts with a panel shell, described at the end, because it suits most list-and-detail apps; drop or reshape it when your app is something else.

## Start from what the user does most

List the actions the app exists for and guess how often each happens. In Embers the list is:

1. Say what happened or what you'd like to do. Several times a week.
2. Tick off a step. Several times a week.
3. Look at what to pick up next. Most times the app opens.
4. Read a project's history, rename it, change its status. Rarely.
5. Change settings. Almost never.

The first three get the top level: no navigation, no clicks before the action. The message box sits in a side panel that stays open on every tab. The Next steps tab lists the open steps of every project, so a step can be ticked where it's read. Everything in 4 is one click away in the project's own tab, and 5 gets a tab of its own.

Do this before drawing anything. Most layouts that feel wrong put a rare action, such as a filter, a create form or a settings panel, in the spot reserved for the common one.

## Act where you read

If the user can see a thing, they should be able to act on it there. A step is ticked in the list where it's shown, not in a dialog. A proposal from the assistant appears directly above the message box that produced it, with Apply as the focused button, so the hands never leave the keyboard: type, Enter to send, Enter to apply, Esc to discard.

Modals and side sheets are for things that would otherwise lose the user's place, such as confirming a delete. They aren't a default container for detail.

## Keep things where they are

Rows that hold their place are easier to hit than rows that move.

- A ticked step stays in place, struck through, until the tab is left. Removing it at once would slide the next row under the cursor.
- The project list is ordered by when each project started, which never changes, so each one keeps its place and the user learns where things are.
- Sorting by something that changes, such as activity, happens when a tab opens, never while the user is looking.

## Make targets big and obvious

- The whole row is the hit target for a tick, not only the box. Rows are at least 40px tall, 52px where ticking is the main job.
- Buttons that do the same thing look the same everywhere. The one action that saves something looks different from every other button.
- Keyboard shortcuts are printed on the button they trigger (`Apply Enter`, `Discard Esc`) so they can be learned without a help page.

## Show the next thing, not everything

Next steps shows the open steps of the most active projects, three steps each, then a line of links for projects that need something else ("No steps yet", "Blocked"). The full list is a tab away. A short list that ends is easier to act on than a long one that scrolls.

Group by what the user can do about it. "No steps yet" and "Blocked" are separate because each asks for a different next move.

## Let width decide

A desktop app gets resized and docked beside other windows. Let rows of tiles wrap (`flex_wrap()` with a `min_w` on each tile) instead of fixing a column count, and let the user drag side panels narrower or wider. Give each panel a `size_range` so it can't squeeze the centre to nothing.

## How the layout was chosen

Embers went through two rounds of four complete redesigns, each built in its own git worktree and screenshotted on the same demo data. The first round started from themes (a technical manual, a logbook, a star chart) and looked like costumes. The second started from how each screen is used, and borrowed visual rules from design systems instead of whole aesthetics:

| Design    | Idea                                                                  | Borrowed from                 |
| --------- | --------------------------------------------------------------------- | ----------------------------- |
| Split     | Keyboard list on the left, detail on the right                        | Linear, Material dark theme   |
| Desk      | Message box and one combined checklist, project cells in fixed places | Teenage Engineering, Material |
| Lanes     | Columns by what each project needs next                               | IBM Carbon                    |
| Companion | A narrow window to dock beside a game                                 | Apple HIG dark mode           |

Desk won because the two common actions needed no navigation at all. Later, Embers moved to GPUI and took the shape of Zed's editor: Desk's checklist became the first tab, its project cells became the left panel, and the message box moved into a right panel that stays put across tabs. For a new app, repeat the exercise: three or four different flows, real data, screenshots side by side, then pick on how quickly the common actions happen.

Sources worth reading before starting:

- [Linear: How we redesigned the Linear UI](https://linear.app/blog/how-we-redesigned-the-linear-ui)
- [Material Design: Dark theme](https://m2.material.io/design/color/dark-theme)
- [Apple HIG: Dark mode](https://developer.apple.com/design/human-interface-guidelines/dark-mode)
- [IBM Carbon: Themes](https://carbondesignsystem.com/elements/themes/overview/)
- [Superhuman: building a command palette](https://blog.superhuman.com/how-to-build-a-remarkable-command-palette/)

## The panel shell

`app/src/views/workspace.rs` lays out the window after Zed:

```
┌──────────┬──────────────────────────────┬─────────────┐
│ left     │ tab │ tab │ tab               │ right       │
│ panel    ├──────────────────────────────┤ panel       │
│          │                              │ (optional)  │
│ a list   │ the page for the active tab  │ a tool that │
│          │                              │ stays open  │
├──────────┴──────────────────────────────┴─────────────┤
│ status bar                                            │
└───────────────────────────────────────────────────────┘
```

- The left panel lists what the app is about: projects, files, views. It's ordered by something stable, and clicking an item opens it in a tab.
- Tabs let a few things stay open at once. The first tab is pinned and is where the most common action happens.
- A right panel holds a tool that should stay open whatever tab is active, such as Embers' message box. The template leaves it out; add one with another `resizable_panel()` in `workspace.rs`.
- The status bar carries quiet facts that change on their own: a background job's state, a count, the last error.

It fits apps with a list of things and detail for each. A one-screen utility, a monitor or a wizard probably wants a single pane and no tabs.
