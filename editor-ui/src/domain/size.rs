/// A drawable size in physical pixels. Both dimensions are always at least one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SurfaceSize {
    width: u32,
    height: u32,
}

impl SurfaceSize {
    pub const MIN: Self = Self {
        width: 1,
        height: 1,
    };

    /// Returns `None` for empty sizes, as reported by minimized windows and hidden canvases.
    pub fn new(width: u32, height: u32) -> Option<Self> {
        (width > 0 && height > 0).then_some(Self { width, height })
    }

    pub fn width(self) -> u32 {
        self.width
    }

    pub fn height(self) -> u32 {
        self.height
    }

    /// Limits each dimension to `max`.
    pub fn clamped(self, max: u32) -> Self {
        Self {
            width: self.width.clamp(1, max),
            height: self.height.clamp(1, max),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_sizes_are_rejected() {
        assert_eq!(SurfaceSize::new(0, 600), None);
        assert_eq!(SurfaceSize::new(800, 0), None);
    }

    #[test]
    fn clamping_limits_only_the_oversized_dimension() {
        let size = SurfaceSize::new(800, 5000).unwrap();
        assert_eq!(Some(size.clamped(2048)), SurfaceSize::new(800, 2048));
    }
}
