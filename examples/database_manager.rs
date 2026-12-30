//! Run with cargo run --example database_manager. Data stays in memory.
#[path = "shared/launch.rs"]
mod launch;
mod shared;
fn main() {
    launch::run(0);
}
