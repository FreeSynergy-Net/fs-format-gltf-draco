//! Pattern: Adapter – a glTF binary that needs the Draco mesh compression goes in, the same model as plain glTF binary comes out.
//!
//! The core is plain functions, independent of any format trait: [`measure`] reads what the file REQUIRES (the glTF
//! `extensionsRequired`) so the catalog can pick the package that owns all of them, and [`to_plain_gltf`] decodes under
//! [`Limits`] and returns bytes that need no extension. The trait impl of the format family is a thin wrapper over these two
//! and comes with the released model format trait (card in CHECKLIST.md).
//!
//! The decoder is foreign code (`draco-gltf`, `draco-core`; Apache-2.0, pure Rust) used unchanged: it has no filesystem or
//! network access here (external files are denied), and every bound of [`Limits`] is checked before and after the decode.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod error;
mod limits;
mod measure;
mod plain;
mod prune;

pub use error::Error;
pub use limits::{Floor, Limits};
pub use measure::{Measured, measure};
pub use plain::to_plain_gltf;
