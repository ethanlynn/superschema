#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    /// The start byte-offset in a source.
    pub start: usize,
    /// The exclusive end byte-offset in a source.
    pub end: usize,
}
