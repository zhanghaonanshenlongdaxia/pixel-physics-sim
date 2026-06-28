//! Pure-Rust pixel physics simulation core.
//!
//! This crate has no Godot dependency and can be tested with `cargo test`.

pub mod data;
pub mod dispatch;
pub mod material;
pub mod pixel;
pub mod reaction;
pub mod registry;
pub mod world;

pub use pixel::Pixel;
pub use world::World;
