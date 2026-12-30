//! Reproducible headless scroll workload. Count row callbacks independently of wall-clock noise.
use gpui::{
    Context, ScrollStrategy, TestAppContext, UniformListScrollHandle, Window, div, prelude::*, px,
};
use gpui_flowbite::VirtualList;
use std::{cell::Cell, rc::Rc, time::Instant};

struct Workload {
    rows: usize,
    calls: Rc<Cell<usize>>,
    last: Rc<Cell<usize>>,
    scroll: UniformListScrollHandle,
}
impl Render for Workload {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let calls = self.calls.clone();
        let last = self.last.clone();
        div().w(px(480.)).h(px(360.)).child(
            VirtualList::new("bench", self.rows, move |i, _, _| {
                calls.set(calls.get() + 1);
                last.set(i.max(last.get()));
                div().child(format!("Record {i}"))
            })
            .height(360.)
            .row_height(30.)
            .track_scroll(&self.scroll),
        )
    }
}
fn measure(rows: usize) {
    let mut app = TestAppContext::single();
    let calls = Rc::new(Cell::new(0));
    let last = Rc::new(Cell::new(0));
    let (view, cx) = app.add_window_view(|_, _| Workload {
        rows,
        calls: calls.clone(),
        last: last.clone(),
        scroll: Default::default(),
    });
    cx.run_until_parked();
    let initial = calls.replace(0);
    let mut micros = Vec::new();
    for i in 1..=100 {
        let started = Instant::now();
        view.update(cx, |v, cx| {
            v.scroll
                .scroll_to_item((rows - 1) * i / 100, ScrollStrategy::Center);
            cx.notify();
        });
        cx.run_until_parked();
        micros.push(started.elapsed().as_micros());
    }
    micros.sort_unstable();
    println!(
        "rows={rows} initial_callbacks={initial} scroll_callbacks={} median_us={} p95_us={} last={}",
        calls.get(),
        micros[49],
        micros[94],
        last.get()
    );
    assert_eq!(
        last.get(),
        rows - 1,
        "scroll did not reach the final record"
    );
    assert!(
        (1..=64).contains(&initial) && (100..=6400).contains(&calls.get()),
        "work should scale with viewport height"
    );
    app.quit();
}
fn main() {
    for rows in [1_000, 100_000] {
        measure(rows);
    }
}
