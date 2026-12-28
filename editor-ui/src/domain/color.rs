/// An opaque color in the sRGB color space.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Srgb([u8; 3]);

impl Srgb {
    /// Creates a color from its `0xRRGGBB` notation.
    pub const fn from_hex(hex: u32) -> Self {
        let [_, r, g, b] = hex.to_be_bytes();
        Self([r, g, b])
    }

    /// Gamma-encoded channels in `0.0..=1.0`.
    pub fn encoded(self) -> [f64; 3] {
        self.0.map(|channel| f64::from(channel) / 255.0)
    }

    /// Linear-light channels in `0.0..=1.0`.
    pub fn linear(self) -> [f64; 3] {
        self.encoded().map(decode_gamma)
    }
}

fn decode_gamma(encoded: f64) -> f64 {
    if encoded <= 0.04045 {
        encoded / 12.92
    } else {
        ((encoded + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_notation_maps_to_channels_in_order() {
        assert_eq!(Srgb::from_hex(0x1e2f3a), Srgb([0x1e, 0x2f, 0x3a]));
    }

    #[test]
    fn linear_channels_encode_back_to_the_original_color() {
        let encode = |linear: f64| 1.055 * linear.powf(1.0 / 2.4) - 0.055;
        let color = Srgb::from_hex(0x1e1e2e);

        for (linear, encoded) in color.linear().into_iter().zip(color.encoded()) {
            assert!((encode(linear) - encoded).abs() < 1e-4);
        }
    }
}
