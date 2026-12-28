use winit::event::WindowEvent;

use crate::domain::SurfaceSize;

/// What the application should do in response to a window event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Exit,
    Resize(SurfaceSize),
    RequestRedraw,
    Draw,
}

impl Action {
    /// Returns `None` for events that need no response.
    pub fn from_event(event: &WindowEvent) -> Option<Self> {
        match event {
            WindowEvent::CloseRequested => Some(Self::Exit),
            WindowEvent::Resized(size) => {
                SurfaceSize::new(size.width, size.height).map(Self::Resize)
            }
            WindowEvent::Occluded(false) => Some(Self::RequestRedraw),
            WindowEvent::RedrawRequested => Some(Self::Draw),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use winit::dpi::PhysicalSize;

    use super::*;

    #[test]
    fn resizing_to_an_empty_size_is_ignored() {
        let resized = |width, height| {
            Action::from_event(&WindowEvent::Resized(PhysicalSize::new(width, height)))
        };

        assert_eq!(resized(0, 0), None);
        assert_eq!(
            resized(800, 600),
            SurfaceSize::new(800, 600).map(Action::Resize)
        );
    }

    #[test]
    fn a_redraw_is_requested_only_when_the_window_becomes_visible() {
        assert_eq!(
            Action::from_event(&WindowEvent::Occluded(false)),
            Some(Action::RequestRedraw)
        );
        assert_eq!(Action::from_event(&WindowEvent::Occluded(true)), None);
    }
}
