//! Run with cargo run --example admin_dashboard. Data stays in memory.
#[path = "shared/launch.rs"]
mod launch;
mod shared;
fn main() {
    launch::run(2);
}
