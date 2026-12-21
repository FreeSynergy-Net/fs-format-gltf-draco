//! Pattern: Value Object – the bounds of one conversion, handed in by the caller (profile data); [`Floor`] is what no profile may raise.

/// Pattern: Value Object – the bounds of one conversion. The defaults are changeable data; the caller reads its profile and
/// passes the values, and [`Limits::within_floor`] lowers any value that is above the floor of the code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Limits {
    /// Largest input file, in bytes.
    pub max_input_bytes: u64,
    /// Most points (vertices) one Draco stream may decode to.
    pub max_points: u64,
    /// Most faces one Draco stream may decode to.
    pub max_faces: u64,
    /// Most decoded attribute bytes of one Draco stream.
    pub max_decoded_bytes: u64,
    /// Largest output file, in bytes.
    pub max_output_bytes: u64,
    /// Output size at most this many times the input size (the decompression-bomb guard).
    pub max_ratio: u32,
}

/// Pattern: Value Object – the highest value of each bound; code, no profile may raise it (stricter yes, weaker never).
#[derive(Clone, Copy, Debug)]
pub struct Floor;

impl Floor {
    /// Input file.
    pub const INPUT_BYTES: u64 = 256 * 1024 * 1024;
    /// Points of one stream.
    pub const POINTS: u64 = 20_000_000;
    /// Faces of one stream.
    pub const FACES: u64 = 40_000_000;
    /// Decoded attribute bytes of one stream.
    pub const DECODED_BYTES: u64 = 1024 * 1024 * 1024;
    /// Output file.
    pub const OUTPUT_BYTES: u64 = 1024 * 1024 * 1024;
    /// Output to input ratio.
    pub const RATIO: u32 = 64;
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_input_bytes: 64 * 1024 * 1024,
            max_points: 5_000_000,
            max_faces: 10_000_000,
            max_decoded_bytes: 512 * 1024 * 1024,
            max_output_bytes: 256 * 1024 * 1024,
            max_ratio: 32,
        }
    }
}

impl Limits {
    /// With another largest input file.
    #[must_use]
    pub const fn with_max_input_bytes(mut self, bytes: u64) -> Self {
        self.max_input_bytes = bytes;
        self
    }

    /// With another most points of one stream.
    #[must_use]
    pub const fn with_max_points(mut self, points: u64) -> Self {
        self.max_points = points;
        self
    }

    /// With another most faces of one stream.
    #[must_use]
    pub const fn with_max_faces(mut self, faces: u64) -> Self {
        self.max_faces = faces;
        self
    }

    /// With another most decoded attribute bytes of one stream.
    #[must_use]
    pub const fn with_max_decoded_bytes(mut self, bytes: u64) -> Self {
        self.max_decoded_bytes = bytes;
        self
    }

    /// With another largest output file.
    #[must_use]
    pub const fn with_max_output_bytes(mut self, bytes: u64) -> Self {
        self.max_output_bytes = bytes;
        self
    }

    /// With another output to input ratio.
    #[must_use]
    pub const fn with_max_ratio(mut self, ratio: u32) -> Self {
        self.max_ratio = ratio;
        self
    }

    /// The same bounds, each lowered to the floor where it is above it.
    #[must_use]
    pub fn within_floor(self) -> Self {
        Self {
            max_input_bytes: self.max_input_bytes.min(Floor::INPUT_BYTES),
            max_points: self.max_points.min(Floor::POINTS),
            max_faces: self.max_faces.min(Floor::FACES),
            max_decoded_bytes: self.max_decoded_bytes.min(Floor::DECODED_BYTES),
            max_output_bytes: self.max_output_bytes.min(Floor::OUTPUT_BYTES),
            max_ratio: self.max_ratio.min(Floor::RATIO),
        }
    }
}
