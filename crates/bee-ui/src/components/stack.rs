use crate::theme::bootstrap_tokens;

/// Horizontal alignment of an `HStack`'s children.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HStackJustify {
    #[default]
    Start,
    /// Packs children against the right edge. Children are laid out right-to-left, so the first
    /// child is rightmost.
    End,
}

/// Lays children out left-to-right at their natural (content) width, vertically centered.
///
/// Unlike `Row`, an `HStack` does not divide the available width into grid columns, which
/// makes it the right fit for toolbars and inline control groups (Bootstrap's `.hstack`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HStack {
    pub gap: f32,
    pub wrap: bool,
    pub justify: HStackJustify,
}

impl HStack {
    pub fn new() -> Self {
        Self {
            gap: bootstrap_tokens::spacing().sm,
            wrap: false,
            justify: HStackJustify::Start,
        }
    }

    /// Horizontal space between adjacent children.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Wrap children onto additional lines when they overflow the available width.
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Packs children against the start or end edge. Ignored when `wrap` is set.
    pub fn justify(mut self, justify: HStackJustify) -> Self {
        self.justify = justify;
        self
    }

    pub fn resolved_gap(self) -> f32 {
        self.gap.max(0.0)
    }
}

impl Default for HStack {
    fn default() -> Self {
        Self::new()
    }
}
