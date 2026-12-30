//! Run with cargo run --example file_explorer. Data stays in memory.
#[path = "shared/launch.rs"]
mod launch;
mod shared;
fn main() {
    launch::run(1);
}
