use super::Srgb;

const EDITOR_BACKGROUND: Srgb = Srgb::from_hex(0x1e1e2e);

/// A description of one frame. Painting it is up to the graphics layer.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub background: Srgb,
}

/// Describes what the editor currently looks like.
pub fn editor_scene() -> Scene {
    Scene {
        background: EDITOR_BACKGROUND,
    }
}
