use crate::event::SafeAreaInsets;
use crate::Vec2d;

const DEFAULT_MIN_DESKTOP_WIDTH: f64 = 860.;

/// Controls how the system bars (status bar and navigation bar) icons and
/// text are tinted, on platforms that support it (currently Android and iOS;
/// iOS only has a status bar).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SystemBarAppearance {
    /// Pick dark or light system-bar icons automatically based on the
    /// luminance of the window's background color: a light background gets
    /// dark icons, a dark background gets light icons. This is the default.
    #[default]
    Auto,
    /// Force dark icons/text in the system bars (best for light backgrounds).
    DarkIcons,
    /// Force light icons/text in the system bars (best for dark backgrounds).
    LightIcons,
}

/// A screen-orientation lock, on platforms that rotate (Android and iOS).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ScreenOrientation {
    /// No lock: the screen follows the device and the user's rotation
    /// setting, within what the app's manifest / Info.plist allows.
    #[default]
    Auto,
    /// Portrait, either way up where the platform allows it.
    Portrait,
    /// Landscape, either way round.
    Landscape,
}

/// Whether the UI that the OS draws for the app is light or dark.
/// See [`crate::Cx::set_native_appearance`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum NativeAppearance {
    /// Follow the OS's own light/dark setting.
    #[default]
    System,
    Light,
    Dark,
}

/// The current context data relevant to adaptive views.
/// Later to be expanded with more context data like platfrom information, accessibility settings, etc.
///
/// `Default` is written out, not derived: see `text_scale`.
#[derive(Clone, Debug)]
pub struct DisplayContext {
    /// The event ID that last updated the display context
    pub updated_on_event_id: u64,
    /// The current screen size
    pub screen_size: Vec2d,
    /// Safe area insets for the current window in Makepad layout points
    /// (non-zero on devices with notches, rounded corners, home indicators, etc.)
    pub safe_area_insets: SafeAreaInsets,
    /// Controls the tint of the system bar (status/navigation bar) icons.
    /// Set via [`crate::Cx::set_system_bar_appearance`]; resolved and applied
    /// by the `Window` widget.
    pub system_bar_appearance: SystemBarAppearance,
    /// Set via [`crate::Cx::set_native_appearance`], `None` until the app first sets it.
    pub(crate) native_appearance: Option<NativeAppearance>,
    /// The text size multiplier the user asked for in the OS settings (`1.0` normal; Android up
    /// to `2.0`). Brasa fork, parche 22 (D45). SEPARATE from the screen density: "display size"
    /// is how much fits, "font size" whether anyone can READ it. Widgets that lay text out
    /// multiply their font size by it. `1.0` where the platform does not report it; NEVER `0.0`,
    /// which scales every glyph to nothing with no error anywhere (hence the hand-written
    /// `Default`).
    pub text_scale: f64,
}

impl Default for DisplayContext {
    fn default() -> Self {
        Self {
            updated_on_event_id: 0,
            screen_size: Vec2d::default(),
            safe_area_insets: SafeAreaInsets::default(),
            system_bar_appearance: SystemBarAppearance::default(),
            native_appearance: None,
            // the neutral multiplier, not zero: see the field
            text_scale: 1.0,
        }
    }
}

impl DisplayContext {
    pub fn is_desktop(&self) -> bool {
        self.screen_size.x >= DEFAULT_MIN_DESKTOP_WIDTH
    }

    /// Whether the given width qualifies as the wide "desktop" layout.
    /// Useful as a fallback signal when `screen_size` isn't known yet.
    pub fn is_desktop_width(&self, width: f64) -> bool {
        width >= DEFAULT_MIN_DESKTOP_WIDTH
    }

    pub fn is_screen_size_known(&self) -> bool {
        self.screen_size.x != 0.0 && self.screen_size.y != 0.0
    }
}
