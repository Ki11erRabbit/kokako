
#[derive(PartialEq, Copy, Clone, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    /// This is for if the range was made internally and therefore invalid
    pub hide: bool
}


impl Span {
    pub fn new(start: usize, end: usize, hide: bool) -> Self {
        Span { start, end, hide }
    }
}