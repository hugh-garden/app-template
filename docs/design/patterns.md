# Patterns

Pieces from Embers and the template that worked, written against `app/src/theme.rs`. Copy what fits; whether an app needs them depends on what it does. Each one is a function that takes the palette and returns an element; the caller attaches the click handler with `cx.listener`, which calls one method in `actions/`.

## Panel list row

A row in a side panel: small marker, title that truncates, a count on the right. Selected rows use `surface_raised`.

```rust
fn row(title: &str, count: u32, selected: bool, id: u64, p: &Palette) -> Stateful<Div> {
    div()
        .id(("row", id))
        .flex()
        .items_center()
        .gap_2()
        .h(theme::LIST_ROW)
        .px_3()
        .text_size(theme::SM)
        .font_weight(theme::TEXT)
        .cursor_pointer()
        .when(selected, |d| d.bg(p.surface_raised))
        .hover(|s| s.bg(p.surface_hover))
        .child(div().flex_1().min_w_0().truncate().child(title.to_owned()))
        .child(
            div()
                .font_family(theme::MONO)
                .text_size(theme::XS)
                .text_color(p.text_3)
                .child(count.to_string()),
        )
}
```

## Segment meter

Five segments for a level that decays or fills, such as activity. Segments read faster than a percentage. Use 6×10px in the page and 3×9px in a list row. Pair it with the level word, or put the word in a tooltip when space is short.

```rust
fn meter(lit: usize, p: &Palette) -> Div {
    div().flex().gap(theme::GAP).children((1..=5).map(|n| {
        div()
            .w(px(6.))
            .h(px(10.))
            .bg(if n <= lit { p.signal } else { p.signal_off })
    }))
}
```

## Tick row

The whole row is the target. The box is drawn from the palette, so it follows both schemes. A done row stays in place, struck through, until the user leaves the tab.

```rust
fn tick_row(text: &str, done: bool, id: u64, p: &Palette) -> Stateful<Div> {
    div()
        .id(("step", id))
        .group("tick")
        .flex()
        .items_center()
        .gap_3()
        .min_h(theme::ROW)
        .px_4()
        .bg(p.surface)
        .hover(|s| s.bg(p.surface_hover))
        .cursor_pointer()
        .child(
            div()
                .size(px(20.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS)
                .border(px(1.5))
                .border_color(if done { p.text_2 } else { p.text_3 })
                .group_hover("tick", |s| s.border_color(p.text))
                .when(done, |d| d.bg(p.text_2).child(div().text_color(p.surface).child("✓"))),
        )
        .child(
            div()
                .font_weight(theme::TEXT)
                .when(done, |d| d.text_color(p.text_3).line_through())
                .child(text.to_owned()),
        )
}
```

## Pending change

Anything the app worked out but hasn't saved: a parsed message, a suggested edit. It appears where the user is looking, uses the accent and nothing else does, and takes keyboard focus so Enter applies and Esc discards.

```rust
div()
    .flex()
    .flex_col()
    .gap_3()
    .p_4()
    .pl_6()
    .border_l(px(3.))
    .border_color(p.accent)
    .rounded(theme::RADIUS)
    .bg(p.accent_soft)
    .child(div().text_size(theme::SM).text_color(p.accent).child("New project"))
    .child(body)
    .child(footer) // Apply (Kind::Accent) with "Enter", Discard (Kind::Quiet) with "Esc"
```

When it appears, move focus to the workspace so Enter reaches it, and handle the keys on the root:

```rust
window.focus(&self.focus, cx);
// in render: .track_focus(&self.focus).on_key_down(cx.listener(Self::on_key))
```

## Buttons with key hints

`ui/button.rs` has three kinds: `Accent` for the one action that saves, `Plain` on a raised surface, and `Quiet` with no fill. A key hint goes inside the button in mono:

```rust
button("apply", "Apply", Some("Enter"), Kind::Accent, &p)
    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.apply(window, cx)))
```

## Tab with a close button

The close button shows on hover and on the active tab, and stops the click reaching the tab under it. See `views/tabs.rs`.

```rust
.child(
    div()
        .id(("close", key))
        .invisible()
        .when(active, Styled::visible)
        .group_hover("tab", Styled::visible)
        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
            cx.stop_propagation();
            this.close_tab(route, window, cx);
        }))
        .child("×"),
)
```

## Stepper

For a number with sensible values, −/+ move through presets instead of counting by one, so 5 seconds goes to 10, then 30. See `logic/steps.rs` and `views/settings.rs`.

```rust
pub const INTERVAL_SECS: [u64; 9] = [1, 2, 5, 10, 30, 60, 300, 900, 3600];
s.sample_interval_secs = step(&INTERVAL_SECS, s.sample_interval_secs, up);
```

## Live updates from a thread

A worker thread sends on an `async_channel`, and a task in the view receives and updates state. Nothing polls. See `main.rs` and `state.rs`.

```rust
let (tx, rx) = async_channel::unbounded();
let svc = Service::start(move |sample| {
    let _ = tx.try_send(sample.clone());
})?;

// in Workspace::new
cx.spawn(async move |this, cx| {
    while let Ok(sample) = rx.recv().await {
        if this.update(cx, |this, cx| this.on_sample(sample, cx)).is_err() {
            break;
        }
    }
})
```

## Label and value

Small facts about an item (status, last touched, started) as a row of tiles, label above value. Tiles wrap at narrow widths.

```rust
fn fact(name: &'static str, value: impl IntoElement, p: &Palette) -> Div {
    div()
        .flex_1()
        .min_w(px(120.))
        .flex()
        .flex_col()
        .gap_1()
        .px_4()
        .py_3()
        .bg(p.surface)
        .child(div().text_size(theme::XS).text_color(p.text_3).child(name))
        .child(value)
}
```
