//! The scroll panel, drawn in a test window: how far it scrolls, its bar,
//! and the bar's press and drag, up and down and from side to side.

use gpui::{
    Axis, Context, Modifiers, MouseButton, Render, ScrollDelta, ScrollEvent, ScrollHandle,
    TestAppContext, VisualTestContext, Window, div, point, prelude::*, px, rgb,
};
use gpui_plus::scroll::{BarColors, TRACK_W, panel};

/// A 200 × 100 panel, at the window's corner, of ten 100 × 50 children.
struct Ten {
    axis: Axis,
    scroll: ScrollHandle,
}

impl Render for Ten {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let colors = BarColors {
            thumb: rgb(0x888888).into(),
            held: rgb(0xaaaaaa).into(),
        };
        let panel = panel("ten", colors)
            .track(&self.scroll)
            .w(px(200.))
            .h(px(100.));
        let panel = if self.axis == Axis::Horizontal {
            panel.horizontal()
        } else {
            panel
        };
        div()
            .size_full()
            .child(panel.children((0..10).map(|i| div().id(i).flex_none().w(px(100.)).h(px(50.)))))
    }
}

fn open(axis: Axis, cx: &mut TestAppContext) -> (ScrollHandle, &mut VisualTestContext) {
    let scroll = ScrollHandle::new();
    let handle = scroll.clone();
    let (_, cx) = cx.add_window_view(|_, _| Ten {
        axis,
        scroll: handle,
    });
    // Laid out once, it knows how much there is, and draws its bar.
    cx.run_until_parked();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    (scroll, cx)
}

/// Pressed at `x`, `y`, dragged to `to` and let go.
fn drag(cx: &mut VisualTestContext, from: (f32, f32), to: (f32, f32)) {
    let (from, to) = (point(px(from.0), px(from.1)), point(px(to.0), px(to.1)));
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
}

#[gpui::test]
fn a_horizontal_panel_lays_its_children_in_a_row_and_scrolls_sideways(cx: &mut TestAppContext) {
    let (scroll, cx) = open(Axis::Horizontal, cx);
    // Ten 100s in 200: 800 more across; nothing more down, the bar's room
    // below them included.
    assert_eq!(scroll.max_offset().x, px(800.));
    assert_eq!(scroll.max_offset().y, px(0.));
    // The thumb is 80 long (its least, in 200), at the start of the track
    // along the bottom. Pressed near the end of the track, the thumb's
    // middle goes there: as far as it scrolls.
    let track_y = 100. - TRACK_W / 2.;
    cx.simulate_click(point(px(190.), px(track_y)), Modifiers::none());
    assert_eq!(scroll.offset().x, px(-800.));
    // The thumb (120..200 now) dragged back by half the travel left for it
    // (120): half as far.
    drag(cx, (160., track_y), (100., track_y));
    assert_eq!(scroll.offset().x, px(-400.));
    assert_eq!(scroll.offset().y, px(0.));
}

#[gpui::test]
fn a_mouse_wheel_scrolls_a_horizontal_panel_sideways(cx: &mut TestAppContext) {
    let (scroll, cx) = open(Axis::Horizontal, cx);
    cx.simulate_event(ScrollEvent {
        position: point(px(100.), px(40.)),
        delta: ScrollDelta::Pixels(point(px(0.), px(-150.))),
        ..Default::default()
    });
    assert_eq!(scroll.offset().x, px(-150.));
}

#[gpui::test]
fn a_vertical_panel_scrolls_up_and_down_as_it_did(cx: &mut TestAppContext) {
    let (scroll, cx) = open(Axis::Vertical, cx);
    // Ten 50s in 100: 400 more down.
    assert_eq!(scroll.max_offset().y, px(400.));
    assert_eq!(scroll.max_offset().x, px(0.));
    let track_x = 200. - TRACK_W / 2.;
    cx.simulate_click(point(px(track_x), px(95.)), Modifiers::none());
    assert_eq!(scroll.offset().y, px(-400.));
    // Thumb 40 long (40% of 100) at 60..100: dragged up 30 of the 60 left
    // for it, half way.
    drag(cx, (track_x, 80.), (track_x, 50.));
    assert_eq!(scroll.offset().y, px(-200.));
}
