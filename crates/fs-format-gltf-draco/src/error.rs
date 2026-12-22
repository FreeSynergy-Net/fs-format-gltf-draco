//! Pattern: Value Object – why a model was not converted.

use std::fmt;

/// Why a model was not converted. Nothing is output after an error.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The bytes are not a glTF binary (`glTF` header, version 2, a JSON chunk first).
    NotGltfBinary,
    /// The file is a glTF binary, but broken; one line for the person.
    Broken(String),
    /// A bound of [`crate::Limits`] was reached; names the bound.
    TooLarge(&'static str),
    /// The file requires an extension this package cannot read (never rendered wrong).
    UnsupportedExtension(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotGltfBinary => f.write_str("not a glTF binary"),
            Self::Broken(why) => write!(f, "broken glTF: {why}"),
            Self::TooLarge(bound) => write!(f, "over the bound: {bound}"),
            Self::UnsupportedExtension(name) => write!(f, "requires the extension {name}"),
        }
    }
}

impl std::error::Error for Error {}
