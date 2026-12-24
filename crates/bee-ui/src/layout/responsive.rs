use super::breakpoint::Breakpoint;

/// A value that varies by breakpoint, with the same Bootstrap-style fallback as `ResponsiveSpan`.
///
/// Use it for non-column values such as spacing. Unlike `ResponsiveSpan`, it accepts any type and
/// does not validate its contents.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Responsive<T> {
    pub xs: T,
    pub sm: Option<T>,
    pub md: Option<T>,
    pub lg: Option<T>,
    pub xl: Option<T>,
    pub xxl: Option<T>,
}

impl<T> Responsive<T> {
    pub const fn new(xs: T) -> Self {
        Self {
            xs,
            sm: None,
            md: None,
            lg: None,
            xl: None,
            xxl: None,
        }
    }

    pub fn sm(mut self, value: T) -> Self {
        self.sm = Some(value);
        self
    }

    pub fn md(mut self, value: T) -> Self {
        self.md = Some(value);
        self
    }

    pub fn lg(mut self, value: T) -> Self {
        self.lg = Some(value);
        self
    }

    pub fn xl(mut self, value: T) -> Self {
        self.xl = Some(value);
        self
    }

    pub fn xxl(mut self, value: T) -> Self {
        self.xxl = Some(value);
        self
    }
}

impl<T: Copy> Responsive<T> {
    /// Resolves the value for the active breakpoint.
    ///
    /// If the active breakpoint has no declaration, the nearest lower declaration is used. For
    /// example, at `Lg` the value is `lg`, else `md`, else `sm`, else `xs`.
    pub fn resolve_for(&self, breakpoint: Breakpoint) -> T {
        [
            (Breakpoint::Xxl, self.xxl),
            (Breakpoint::Xl, self.xl),
            (Breakpoint::Lg, self.lg),
            (Breakpoint::Md, self.md),
            (Breakpoint::Sm, self.sm),
        ]
        .into_iter()
        .find_map(|(declared_at, value)| (declared_at <= breakpoint).then_some(value).flatten())
        .unwrap_or(self.xs)
    }
}

impl<T> From<T> for Responsive<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_with_bootstrap_fallback() {
        let padding = Responsive::new(16.0).md(24.0).xl(48.0);

        assert_eq!(padding.resolve_for(Breakpoint::Xs), 16.0);
        assert_eq!(padding.resolve_for(Breakpoint::Sm), 16.0);
        assert_eq!(padding.resolve_for(Breakpoint::Md), 24.0);
        assert_eq!(padding.resolve_for(Breakpoint::Lg), 24.0);
        assert_eq!(padding.resolve_for(Breakpoint::Xl), 48.0);
        assert_eq!(padding.resolve_for(Breakpoint::Xxl), 48.0);
    }

    #[test]
    fn plain_value_converts_to_constant_responsive_value() {
        let padding: Responsive<f32> = 12.0_f32.into();

        assert_eq!(padding.resolve_for(Breakpoint::Xxl), 12.0);
    }
}
