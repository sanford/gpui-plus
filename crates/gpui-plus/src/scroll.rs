//! A panel that scrolls, with a scrollbar when its content overflows: GPUI
//! scrolls but draws no bar, so nothing shows there's more below (or to the
//! side). The bar's thumb shows how far along and how much there is; drag
//! it, or press the track to jump there.
//!
//! A view keeps a [`ScrollPanel`] per scrolling area and draws through it:
//! - [`ScrollPanel::render`] for plain content, which the panel puts in a
//!   scrolling column;
//! - [`ScrollPanel::around`] for an element that scrolls itself, such as a
//!   `uniform_list` tracking the handle the panel was made from
//!   ([`ScrollPanel::for_list`]).
//!
//! Both take `me`, how to find the panel in the view, for the bar's drag.
//!
//! Anything else that scrolls is a [`panel`], which keeps its own place and
//! drag, so it needs nothing in the view: up and down, or, made
//! [`Panel::horizontal`], from side to side with the bar along its bottom.
//! Nothing should scroll without a bar: an app's clippy.toml can forbid GPUI's
//! `overflow_*_scroll` (see the README); the two here set the style themselves.

use gpui::{
    Along as _, AnyElement, App, Axis, Context, Div, ElementId, Interactivity, MouseButton,
    MouseDownEvent, MouseMoveEvent, Overflow, Pixels, Point, ScrollHandle, Stateful,
    StyleRefinement, UniformListScrollHandle, Window, div, prelude::*, px,
};

/// The thumb's color, and its color while held.
#[derive(Clone, Copy)]
pub struct BarColors {
    pub thumb: gpui::Hsla,
    pub held: gpui::Hsla,
}

/// The room content leaves for the bar (beside it, or below it when it
/// scrolls from side to side).
pub const BAR_W: f32 = 10.0;
/// The track, where a press scrolls: wider than the room left for it, so
/// it's easy to reach; it overlaps the content's edge a little. (Across
/// the bar, whichever way it runs.)
pub const TRACK_W: f32 = 16.0;
/// The thumb's width at rest, and under the pointer or held: big enough to
/// grab, as SuperCapture's old Library had it.
pub const THUMB_W: f32 = 9.0;
pub const THUMB_WIDE: f32 = 12.0;
/// The thumb's least length, however much there is: something to grab in
/// a list of thousands. In a short panel, at most 40% of it.
pub const MIN_THUMB: f32 = 80.0;

pub struct ScrollPanel {
    scroll: ScrollHandle,
    /// The thumb is being dragged: where in it it was grabbed.
    dragging: Option<f32>,
    /// The pointer is over the bar.
    hovered: bool,
}

impl Default for ScrollPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl ScrollPanel {
    pub fn new() -> Self {
        Self {
            scroll: ScrollHandle::new(),
            dragging: None,
            hovered: false,
        }
    }

    /// For a `uniform_list` that tracks `list`: the same scrolling.
    pub fn for_list(list: &UniformListScrollHandle) -> Self {
        Self {
            scroll: list.0.borrow().base_handle.clone(),
            dragging: None,
            hovered: false,
        }
    }

    pub fn handle(&self) -> &ScrollHandle {
        &self.scroll
    }

    /// An element that scrolls, `id` naming it, filled by `fill` (its
    /// layout and children: they're its own, so `ScrollHandle::scroll_to_item`
    /// finds them), with the bar over its right edge. The caller sizes the
    /// panel (`flex_1`, `w`…).
    pub fn render<V: 'static>(
        &self,
        id: &'static str,
        fill: impl FnOnce(gpui::Stateful<gpui::Div>) -> gpui::Stateful<gpui::Div>,
        c: impl Into<BarColors>,
        window: &Window,
        cx: &mut Context<V>,
        me: fn(&mut V) -> &mut ScrollPanel,
    ) -> gpui::Div {
        let scrolling = scrolls(div().id(id), Axis::Vertical)
            .size_full()
            .pr(px(BAR_W + 6.0))
            .track_scroll(&self.scroll)
            .on_scroll(cx.listener(|_, _, _, cx| cx.notify()));
        let scrolling = fill(scrolling);
        self.around(scrolling, c.into(), window, cx, me)
    }

    /// The bar over the right edge of `scrolling`, an element scrolled by
    /// this panel's handle.
    pub fn around<V: 'static>(
        &self,
        scrolling: impl IntoElement,
        c: impl Into<BarColors>,
        window: &Window,
        cx: &mut Context<V>,
        me: fn(&mut V) -> &mut ScrollPanel,
    ) -> gpui::Div {
        // How much there is is known once it's been laid out; draw again
        // then, so the bar shows from the start.
        if self.scroll.bounds().size.height <= px(0.0) {
            window.request_animation_frame();
        }
        div()
            .relative()
            .min_h(px(0.0))
            .child(scrolling)
            .children(self.bar(c.into(), cx, me))
            // The bar is drawn from the last layout's sizes: once this one
            // is laid out, if whether there's more than fits has changed
            // (a panel grown by a click, with nothing else to draw again),
            // the view draws once more, so the bar comes or goes now. The
            // view itself: the window drawing again reuses a view's last
            // drawing unless the view says it changed.
            .child({
                let (handle, shown, view) =
                    (self.scroll.clone(), self.thumb().is_some(), cx.entity_id());
                gpui::canvas(
                    move |_, _, cx| {
                        let now = handle.bounds().size.height > px(0.0)
                            && handle.max_offset().y.as_f32() > 0.5;
                        if now != shown {
                            cx.defer(move |cx| cx.notify(view));
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_0()
            })
    }

    fn thumb(&self) -> Option<(f32, f32)> {
        thumb(&self.scroll, Axis::Vertical)
    }

    fn bar<V: 'static>(
        &self,
        c: BarColors,
        cx: &mut Context<V>,
        me: fn(&mut V) -> &mut ScrollPanel,
    ) -> Option<AnyElement> {
        let (top, h) = self.thumb()?;
        let wide = self.hovered || self.dragging.is_some();
        Some(
            div()
                .id("scrollbar")
                .absolute()
                .top_0()
                .bottom_0()
                .right_0()
                .w(px(TRACK_W))
                .cursor_default()
                .on_hover(cx.listener(move |v, hovered: &bool, _, cx| {
                    me(v).hovered = *hovered;
                    cx.notify();
                }))
                // Held, it keeps the mouse: its moves and release come here
                // wherever the pointer goes, out of the window too.
                .capture_mouse(MouseButton::Left)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |v, ev: &MouseDownEvent, _, cx| {
                        let p = me(v);
                        let grab = press(&p.scroll, ev.position, Axis::Vertical);
                        p.dragging = Some(grab);
                        scroll_to(&p.scroll, ev.position, grab, Axis::Vertical);
                        cx.stop_propagation();
                        cx.notify();
                    }),
                )
                .on_mouse_move(cx.listener(move |v, ev: &MouseMoveEvent, _, cx| {
                    let p = me(v);
                    if let Some(grab) = p.dragging {
                        if ev.pressed_button == Some(MouseButton::Left) {
                            scroll_to(&p.scroll, ev.position, grab, Axis::Vertical);
                        } else {
                            p.dragging = None;
                        }
                        cx.notify();
                    }
                }))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(move |v, _, _, cx| {
                        if me(v).dragging.take().is_some() {
                            cx.notify();
                        }
                    }),
                )
                .child(thumb_div(
                    top,
                    h,
                    wide,
                    if wide { c.held } else { c.thumb },
                    Axis::Vertical,
                ))
                .into_any_element(),
        )
    }
}

/// `el`, scrolling along `axis`: what `overflow_y_scroll` or
/// `overflow_x_scroll` does, which only this file may (clippy.toml), so
/// nothing scrolls without its bar. Scrolling only from side to side, a
/// mouse's wheel turns it that way too (GPUI's own rule).
fn scrolls(mut el: Stateful<Div>, axis: Axis) -> Stateful<Div> {
    match axis {
        Axis::Vertical => el.style().overflow.y = Some(Overflow::Scroll),
        Axis::Horizontal => el.style().overflow.x = Some(Overflow::Scroll),
    }
    el
}

/// How far it can scroll along `axis`, and how far it has, both from 0.
/// GPUI's offsets go negative as it scrolls; these don't.
fn scrolled(scroll: &ScrollHandle, axis: Axis) -> (f32, f32) {
    let max = scroll.max_offset().along(axis).as_f32();
    (
        max,
        (-scroll.offset().along(axis).as_f32()).clamp(0.0, max.max(0.0)),
    )
}

/// The thumb's start and length along the track, if there's more than
/// fits.
fn thumb(scroll: &ScrollHandle, axis: Axis) -> Option<(f32, f32)> {
    let view = scroll.bounds().size.along(axis).as_f32();
    let (max, scrolled) = scrolled(scroll, axis);
    if view <= 0.0 || max <= 0.5 {
        return None;
    }
    let least = MIN_THUMB.min(view * 0.4).max(24.0);
    let len = (view * view / (view + max)).max(least).min(view);
    Some((scrolled / max * (view - len), len))
}

/// A press on the track at `at` (window coordinates): where in the thumb
/// it's held. On the thumb, where it was pressed, so it doesn't jump;
/// elsewhere its middle, which goes there.
fn press(scroll: &ScrollHandle, at: Point<Pixels>, axis: Axis) -> f32 {
    let Some((start, len)) = thumb(scroll, axis) else {
        return 0.0;
    };
    let at = (at.along(axis) - scroll.bounds().origin.along(axis)).as_f32();
    if (start..=start + len).contains(&at) {
        at - start
    } else {
        len / 2.0
    }
}

/// Scroll so the thumb, held `grab` along from its start, is at `at`
/// (window coordinates).
fn scroll_to(scroll: &ScrollHandle, at: Point<Pixels>, grab: f32, axis: Axis) {
    let track = scroll.bounds();
    let Some((_, len)) = thumb(scroll, axis) else {
        return;
    };
    let view = track.size.along(axis).as_f32();
    let (max, _) = scrolled(scroll, axis);
    let along =
        ((at.along(axis) - track.origin.along(axis)).as_f32() - grab) / (view - len).max(1.0);
    let offset = scroll
        .offset()
        .apply_along(axis, |_| px(-(along.clamp(0.0, 1.0) * max)));
    scroll.set_offset(offset);
}

/// The thumb, `wide` under the pointer or held, in the middle of the track.
fn thumb_div(start: f32, len: f32, wide: bool, color: gpui::Hsla, axis: Axis) -> Div {
    let w = if wide { THUMB_WIDE } else { THUMB_W };
    let across = px((TRACK_W - w) / 2.0);
    let thumb = div().absolute().rounded_full().bg(color);
    match axis {
        Axis::Vertical => thumb.right(across).top(px(start)).w(px(w)).h(px(len)),
        Axis::Horizontal => thumb.bottom(across).left(px(start)).h(px(w)).w(px(len)),
    }
}

/// A column that scrolls up and down, with the bar over its right edge
/// when there's more than fits; or, made [`Panel::horizontal`], a row that
/// scrolls from side to side, the bar along its bottom.
///
/// Style it as its place needs: sized (`size_full`, `flex_1`) it fills
/// that; with only a `max_h` (a `max_w`, across) it's as big as what it
/// holds up to that, then scrolls. Its children go in a column (a row)
/// inside what scrolls; [`Panel::content`] styles that (padding, gaps).
/// Handlers go on it as on a div. It keeps its place and the bar's drag
/// itself, by `id`; [`Panel::track`] gives it a handle instead, to scroll
/// it from code.
pub fn panel(id: impl Into<ElementId>, c: impl Into<BarColors>) -> Panel {
    let id = id.into();
    Panel {
        outer: div().id(id.clone()),
        id,
        content: div(),
        handle: None,
        colors: c.into(),
        axis: Axis::Vertical,
        children: Vec::new(),
    }
}

#[derive(IntoElement)]
pub struct Panel {
    id: ElementId,
    outer: Stateful<Div>,
    content: Div,
    handle: Option<ScrollHandle>,
    colors: BarColors,
    axis: Axis,
    children: Vec<AnyElement>,
}

impl Panel {
    /// Scrolling from side to side, its children in a row, the bar along
    /// its bottom.
    pub fn horizontal(mut self) -> Self {
        self.axis = Axis::Horizontal;
        self
    }

    /// Scrolled by `handle`, which code can read and move.
    pub fn track(mut self, handle: &ScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }

    /// Styles the column the children are in (padding, gaps).
    pub fn content(mut self, style: impl FnOnce(Div) -> Div) -> Self {
        self.content = style(self.content);
        self
    }
}

impl Styled for Panel {
    fn style(&mut self) -> &mut StyleRefinement {
        self.outer.style()
    }
}

impl InteractiveElement for Panel {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.outer.interactivity()
    }
}

impl StatefulInteractiveElement for Panel {}

impl ParentElement for Panel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// A [`Panel`]'s own place, where its thumb is held (if it is), and
/// whether the pointer's over its bar.
struct Kept {
    scroll: ScrollHandle,
    dragging: Option<f32>,
    hovered: bool,
}

impl RenderOnce for Panel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let kept = window.use_keyed_state((self.id.clone(), "scroll"), cx, |_, _| Kept {
            scroll: ScrollHandle::new(),
            dragging: None,
            hovered: false,
        });
        let (scroll, wide) = {
            let k = kept.read(cx);
            (
                self.handle.clone().unwrap_or_else(|| k.scroll.clone()),
                k.hovered || k.dragging.is_some(),
            )
        };
        // Known once laid out: draw again then, so the bar shows from the
        // start, and once more if whether it's needed has changed.
        let axis = self.axis;
        if scroll.bounds().size.along(axis) <= px(0.0) {
            window.request_animation_frame();
        }
        let shown = thumb(&scroll, axis);
        let view = window.current_view();
        let c = self.colors;
        let bar = shown.map(|(start, len)| {
            let (kept, hover, scroll) = (kept.clone(), kept.clone(), scroll.clone());
            let (moved, moving, released) = (kept.clone(), scroll.clone(), kept.clone());
            let track = div().id("scrollbar").absolute();
            let track = match axis {
                Axis::Vertical => track.top_0().bottom_0().right_0().w(px(TRACK_W)),
                Axis::Horizontal => track.left_0().right_0().bottom_0().h(px(TRACK_W)),
            };
            track
                .cursor_default()
                .on_hover(move |hovered: &bool, _, cx| {
                    hover.update(cx, |k, cx| {
                        k.hovered = *hovered;
                        cx.notify();
                    });
                })
                // Held, it keeps the mouse: its moves and release come here
                // wherever the pointer goes, out of the window too.
                .capture_mouse(MouseButton::Left)
                .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, _, cx| {
                    let grab = press(&scroll, ev.position, axis);
                    kept.update(cx, |k, cx| {
                        k.dragging = Some(grab);
                        cx.notify();
                    });
                    scroll_to(&scroll, ev.position, grab, axis);
                    cx.stop_propagation();
                })
                .on_mouse_move(move |ev: &MouseMoveEvent, _, cx| {
                    if let Some(grab) = moved.read(cx).dragging {
                        if ev.pressed_button == Some(MouseButton::Left) {
                            scroll_to(&moving, ev.position, grab, axis);
                        } else {
                            moved.update(cx, |k, _| k.dragging = None);
                        }
                        cx.notify(view);
                    }
                })
                .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                    if released.read(cx).dragging.is_some() {
                        released.update(cx, |k, cx| {
                            k.dragging = None;
                            cx.notify();
                        });
                    }
                })
                .child(thumb_div(
                    start,
                    len,
                    wide,
                    if wide { c.held } else { c.thumb },
                    axis,
                ))
        });
        let watched = scroll.clone();
        // Room for the bar, when it's there.
        let room = px(BAR_W + 4.0);
        let content = match axis {
            Axis::Vertical => self
                .content
                .flex()
                .flex_col()
                .when(shown.is_some(), |d| d.pr(room)),
            // As wide as what it holds, which is what overflows.
            Axis::Horizontal => self
                .content
                .flex()
                .flex_row()
                .flex_none()
                .when(shown.is_some(), |d| d.pb(room)),
        };
        // One item, which may shrink below what it holds (`min_h_0`, or
        // `min_w_0` across), so a `max_h` on the panel limits it and it
        // scrolls.
        let outer = self.outer.relative().flex();
        let outer = match axis {
            Axis::Vertical => outer.flex_col().min_h(px(0.0)),
            Axis::Horizontal => outer.flex_row().min_w(px(0.0)),
        };
        let scrolling = scrolls(div().id("scrolls"), axis).flex_auto();
        let scrolling = match axis {
            Axis::Vertical => scrolling.min_h(px(0.0)),
            // A row, so what it holds is as wide as it is, not as the panel.
            Axis::Horizontal => scrolling.min_w(px(0.0)).flex().flex_row(),
        };
        outer
            .child(
                scrolling
                    .track_scroll(&scroll)
                    .on_scroll(move |_, _, cx| cx.notify(view))
                    .child(content.children(self.children)),
            )
            .children(bar)
            .child(
                gpui::canvas(
                    move |_, _, cx| {
                        let now = watched.bounds().size.along(axis) > px(0.0)
                            && watched.max_offset().along(axis).as_f32() > 0.5;
                        if now != shown.is_some() {
                            cx.defer(move |cx| cx.notify(view));
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_0(),
            )
    }
}
