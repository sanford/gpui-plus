//! A panel that scrolls, with a scrollbar when its content overflows: GPUI
//! scrolls but draws no bar, so nothing shows there's more below. The bar's
//! thumb shows how far along and how much there is; drag it, or press the
//! track to jump there.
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
//! drag, so it needs nothing in the view. Nothing should scroll without
//! a bar: an app's clippy.toml can forbid GPUI's `overflow_*_scroll` (see
//! the README); the two here set the style themselves.

use gpui::{
    AnyElement, App, Context, DispatchPhase, Div, ElementId, Interactivity, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Overflow, Pixels, ScrollHandle, Stateful,
    StyleRefinement, UniformListScrollHandle, Window, div, prelude::*, px,
};

/// The thumb's color, and its color while held.
#[derive(Clone, Copy)]
pub struct BarColors {
    pub thumb: gpui::Hsla,
    pub held: gpui::Hsla,
}

/// The room content leaves for the bar.
pub const BAR_W: f32 = 10.0;
/// The track, where a press scrolls: wider than the room left for it, so
/// it's easy to reach; it overlaps the content's edge a little.
pub const TRACK_W: f32 = 16.0;
/// The thumb's width at rest, and under the pointer or held: big enough to
/// grab, as SuperCapture's old Library had it.
pub const THUMB_W: f32 = 9.0;
pub const THUMB_WIDE: f32 = 12.0;
/// The thumb's least height, however much there is: something to grab in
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
        let scrolling = scrolls(div().id(id))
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
        // A held thumb follows the pointer anywhere, out of the window too:
        // the window's moves, not the panel's, which stop at its edge.
        let this = cx.weak_entity();
        let follow = self.dragging.map(|grab| {
            follow_drag(move |ev, cx| {
                this.update(cx, |v, cx| {
                    let p = me(v);
                    match ev {
                        Some(at) => scroll_to(&p.scroll, at.y, grab),
                        None => p.dragging = None,
                    }
                    cx.notify();
                })
                .ok();
            })
        });
        div()
            .relative()
            .min_h(px(0.0))
            .child(scrolling)
            .children(follow)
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
        thumb(&self.scroll)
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
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |v, ev: &MouseDownEvent, _, cx| {
                        let p = me(v);
                        let grab = press(&p.scroll, ev.position.y);
                        p.dragging = Some(grab);
                        scroll_to(&p.scroll, ev.position.y, grab);
                        cx.stop_propagation();
                        cx.notify();
                    }),
                )
                .child(thumb_div(top, h, wide, if wide { c.held } else { c.thumb }))
                .into_any_element(),
        )
    }
}

/// `el`, scrolling up and down: what `overflow_y_scroll` does, which only
/// this file may (clippy.toml), so nothing scrolls without its bar.
fn scrolls(mut el: Stateful<Div>) -> Stateful<Div> {
    el.style().overflow.y = Some(Overflow::Scroll);
    el
}

/// The thumb's top and height in the track, if there's more than fits.
fn thumb(scroll: &ScrollHandle) -> Option<(f32, f32)> {
    let view = scroll.bounds().size.height.as_f32();
    let max = scroll.max_offset().y.as_f32();
    if view <= 0.0 || max <= 0.5 {
        return None;
    }
    let least = MIN_THUMB.min(view * 0.4).max(24.0);
    let h = (view * view / (view + max)).max(least).min(view);
    let scrolled = (-scroll.offset().y.as_f32()).clamp(0.0, max);
    Some((scrolled / max * (view - h), h))
}

/// A press on the track at `y` (window coordinates): where in the thumb
/// it's held. On the thumb, where it was pressed, so it doesn't jump;
/// elsewhere its middle, which goes there.
fn press(scroll: &ScrollHandle, y: Pixels) -> f32 {
    let Some((top, h)) = thumb(scroll) else {
        return 0.0;
    };
    let at = (y - scroll.bounds().origin.y).as_f32();
    if (top..=top + h).contains(&at) {
        at - top
    } else {
        h / 2.0
    }
}

/// Scroll so the thumb, held `grab` down from its top, is at `y` (window
/// coordinates).
fn scroll_to(scroll: &ScrollHandle, y: Pixels, grab: f32) {
    let track = scroll.bounds();
    let Some((_, h)) = thumb(scroll) else { return };
    let view = track.size.height.as_f32();
    let max = scroll.max_offset().y.as_f32();
    let at = ((y - track.origin.y).as_f32() - grab) / (view - h).max(1.0);
    let mut offset = scroll.offset();
    offset.y = px(-(at.clamp(0.0, 1.0) * max));
    scroll.set_offset(offset);
}

/// The thumb, `wide` under the pointer or held, in the middle of the track.
/// For a drag held with the left button (a thumb, a divider): an element
/// that, while it's drawn, hears every move of the pointer, in the window or
/// out of it, as `on(Some(position))`, and the button's release (or a move
/// without it) as `on(None)`. An element's own mouse handlers only hear the
/// pointer while it's over the element, so a drag stops at the window's
/// edge; draw this only while the drag lasts.
pub fn follow_drag(
    on: impl Fn(Option<gpui::Point<Pixels>>, &mut App) + 'static,
) -> impl IntoElement {
    let on = std::rc::Rc::new(on);
    gpui::canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            let moved = on.clone();
            window.on_mouse_event(move |ev: &MouseMoveEvent, phase, _, cx| {
                if phase == DispatchPhase::Bubble {
                    moved(
                        (ev.pressed_button == Some(MouseButton::Left)).then_some(ev.position),
                        cx,
                    );
                }
            });
            let released = on.clone();
            window.on_mouse_event(move |ev: &MouseUpEvent, phase, _, cx| {
                if phase == DispatchPhase::Bubble && ev.button == MouseButton::Left {
                    released(None, cx);
                }
            });
        },
    )
    .absolute()
    .size_0()
}

fn thumb_div(top: f32, h: f32, wide: bool, color: gpui::Hsla) -> Div {
    let w = if wide { THUMB_WIDE } else { THUMB_W };
    div()
        .absolute()
        .right(px((TRACK_W - w) / 2.0))
        .top(px(top))
        .w(px(w))
        .h(px(h))
        .rounded_full()
        .bg(color)
}

/// A column that scrolls up and down, with the bar over its right edge
/// when there's more than fits.
///
/// Style it as its place needs: sized (`size_full`, `flex_1`) it fills
/// that; with only a `max_h` it's as tall as what it holds up to that,
/// then scrolls. Its children go in a column inside what scrolls;
/// [`Panel::content`] styles that column (padding, gaps). Handlers go on it
/// as on a div. It keeps its place and the bar's drag itself, by `id`;
/// [`Panel::track`] gives it a handle instead, to scroll it from code.
pub fn panel(id: impl Into<ElementId>, c: impl Into<BarColors>) -> Panel {
    let id = id.into();
    Panel {
        outer: div().id(id.clone()),
        id,
        content: div(),
        handle: None,
        colors: c.into(),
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
    children: Vec<AnyElement>,
}

impl Panel {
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
        if scroll.bounds().size.height <= px(0.0) {
            window.request_animation_frame();
        }
        let shown = thumb(&scroll);
        let view = window.current_view();
        let c = self.colors;
        let bar = shown.map(|(top, h)| {
            let (kept, hover, scroll) = (kept.clone(), kept.clone(), scroll.clone());
            div()
                .id("scrollbar")
                .absolute()
                .top_0()
                .bottom_0()
                .right_0()
                .w(px(TRACK_W))
                .cursor_default()
                .on_hover(move |hovered: &bool, _, cx| {
                    hover.update(cx, |k, cx| {
                        k.hovered = *hovered;
                        cx.notify();
                    });
                })
                .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, _, cx| {
                    let grab = press(&scroll, ev.position.y);
                    kept.update(cx, |k, cx| {
                        k.dragging = Some(grab);
                        cx.notify();
                    });
                    scroll_to(&scroll, ev.position.y, grab);
                    cx.stop_propagation();
                })
                .child(thumb_div(top, h, wide, if wide { c.held } else { c.thumb }))
        });
        let follow = kept.read(cx).dragging.map(|grab| {
            let (kept, scroll) = (kept.clone(), scroll.clone());
            follow_drag(move |ev, cx| {
                match ev {
                    Some(at) => scroll_to(&scroll, at.y, grab),
                    None => kept.update(cx, |k, _| k.dragging = None),
                }
                cx.notify(view);
            })
        });
        let watched = scroll.clone();
        // A column whose one item may shrink below what it holds
        // (`min_h_0`), so a `max_h` on the panel limits it and it scrolls.
        self.outer
            .relative()
            .flex()
            .flex_col()
            .min_h(px(0.0))
            .children(follow)
            .child(
                scrolls(div().id("scrolls"))
                    .flex_auto()
                    .min_h(px(0.0))
                    .track_scroll(&scroll)
                    .on_scroll(move |_, _, cx| cx.notify(view))
                    // Room for the bar, when it's there.
                    .child(
                        self.content
                            .flex()
                            .flex_col()
                            .when(shown.is_some(), |d| d.pr(px(BAR_W + 4.0)))
                            .children(self.children),
                    ),
            )
            .children(bar)
            .child(
                gpui::canvas(
                    move |_, _, cx| {
                        let now = watched.bounds().size.height > px(0.0)
                            && watched.max_offset().y.as_f32() > 0.5;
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
