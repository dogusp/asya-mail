//! The Mac's title bar.

// Qt hands a window over as the bare pointer of its view.
#![allow(unsafe_code)]

use std::cell::Cell;
use std::ffi::c_void;

use objc2::ffi::{
    OBJC_ASSOCIATION_RETAIN_NONATOMIC, objc_getAssociatedObject, objc_setAssociatedObject,
};
use objc2::rc::{Retained, Weak};
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol};
use objc2::{DefinedClass as _, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSView, NSViewFrameDidChangeNotification, NSWindow, NSWindowButton,
    NSWindowDidExitFullScreenNotification, NSWindowDidResizeNotification, NSWindowStyleMask,
    NSWindowTitleVisibility,
};
use objc2_foundation::{
    NSArray, NSNotification, NSNotificationCenter, NSPoint, NSRect, NSRunLoopCommonModes, NSSize,
    NSUserDefaults, ns_string,
};

/// The window of `view`, an `NSView*` that lives.
fn window_of(view: isize) -> Option<Retained<NSWindow>> {
    // SAFETY: it is null or the living view of a window of Qt's, and this is the main thread, as every call from Qt's.
    unsafe { (view as *const NSView).as_ref() }?.window()
}

/// Where the last of the system's three buttons ends, from the window's left edge; 0 in full screen, where they leave.
#[must_use]
pub fn buttons_end(view: isize) -> f64 {
    let Some(window) = window_of(view) else {
        return 0.0;
    };
    if window.styleMask().contains(NSWindowStyleMask::FullScreen) {
        return 0.0;
    }
    window
        .standardWindowButton(NSWindowButton::ZoomButton)
        .map_or(0.0, |button| {
            let place = button.convertRect_toView(button.bounds(), None);
            place.origin.x + place.size.width
        })
}

/// The system's three buttons, from the left.
const BUTTONS: [NSWindowButton; 3] = [
    NSWindowButton::CloseButton,
    NSWindowButton::MiniaturizeButton,
    NSWindowButton::ZoomButton,
];

/// Puts the system's three buttons into the middle of a title area this `high`, where ours stand.
///
/// Nothing of `AppKit`'s says how high the area is, so its title bar is made as high as ours. (An empty toolbar would do it too, but only for
/// Apple's own heights, and it leaves a strip in full screen.) `AppKit` lays them out as before when the window gets another size or title, or comes back from
/// full screen: [`Keeper`] puts them back. Seen on macOS 27.2.
fn place(window: &NSWindow, high: f64) {
    if window.styleMask().contains(NSWindowStyleMask::FullScreen) {
        return;
    }
    let Some(bar) = bar_of(window) else {
        return;
    };
    let was = bar.frame();
    let now = NSRect::new(
        NSPoint::new(was.origin.x, window.frame().size.height - high),
        NSSize::new(was.size.width, high),
    );
    // What is right already isn't touched: each change is told, and would bring us here again.
    if was != now {
        bar.setFrame(now);
    }
    for button in BUTTONS {
        let Some(button) = window.standardWindowButton(button) else {
            continue;
        };
        let place = button.frame();
        let y = ((high - place.size.height) / 2.0).round();
        if (place.origin.y - y).abs() > f64::EPSILON {
            button.setFrameOrigin(NSPoint::new(place.origin.x, y));
        }
    }
}

/// What holds the system's title bar: the buttons are in the bar, and the bar is in it.
fn bar_of(window: &NSWindow) -> Option<Retained<NSView>> {
    let button = window.standardWindowButton(NSWindowButton::CloseButton)?;
    // SAFETY: a view's superview is a view or nothing, and this is the main thread.
    unsafe { button.superview()?.superview() }
}

struct Kept {
    window: Weak<NSWindow>,
    high: f64,
    /// It is asked for already.
    soon: Cell<bool>,
}

define_class!(
    // SAFETY: NSObject asks nothing of its subclasses, and the class has no `Drop` of its own.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "AsyaMailTitleBarKeeper"]
    #[ivars = Kept]
    /// Keeps a window's buttons where [`place`] put them. It belongs to its window and goes with it.
    struct Keeper;

    unsafe impl NSObjectProtocol for Keeper {}

    impl Keeper {
        /// The window has another size: at once, or the buttons would jump while its edge is pulled.
        #[unsafe(method(resized:))]
        fn resized(&self, _what: &NSNotification) {
            self.put();
        }

        /// The bar has been laid out anew, and its buttons follow only after this was told.
        #[unsafe(method(laidOut:))]
        fn laid_out(&self, _what: &NSNotification) {
            if self.ivars().soon.replace(true) {
                return;
            }
            // SAFETY: a method of NSObject's; the selector is ours and takes one object, which may be none. The modes are Apple's own,
            // so it comes while an edge is pulled too. The run loop holds this object until then.
            unsafe {
                let modes = NSArray::from_slice(&[NSRunLoopCommonModes]);
                let () = msg_send![
                    self,
                    performSelector: sel!(putSoon:),
                    withObject: None::<&AnyObject>,
                    afterDelay: 0.0_f64,
                    inModes: &*modes,
                ];
            }
        }

        #[unsafe(method(putSoon:))]
        fn put_soon(&self, _nothing: Option<&AnyObject>) {
            self.ivars().soon.set(false);
            self.put();
        }
    }
);

impl Keeper {
    fn put(&self) {
        if let Some(window) = self.ivars().window.load() {
            place(&window, self.ivars().high);
        }
    }
}

/// The address says whose object it is that a window has.
static KEEPER: u8 = 0;

/// Puts the system's buttons on one line with ours, in the middle of a title area this `high`, and keeps them there as long as the
/// window lives.
pub fn center_buttons(view: isize, high: f64) {
    let (Some(window), Some(main)) = (window_of(view), MainThreadMarker::new()) else {
        return;
    };
    place(&window, high);
    let key = (&raw const KEEPER).cast::<c_void>();
    let owner: *const NSWindow = &raw const *window;
    // SAFETY: the window lives, and the key is an address of our own.
    if !unsafe { objc_getAssociatedObject(owner.cast::<AnyObject>(), key) }.is_null() {
        return;
    }
    let Some(bar) = bar_of(&window) else {
        return;
    };
    let keeper = Keeper::alloc(main).set_ivars(Kept {
        window: Weak::from_retained(&window),
        high,
        soon: Cell::new(false),
    });
    // SAFETY: `init` of NSObject.
    let keeper: Retained<Keeper> = unsafe { msg_send![super(keeper), init] };
    bar.setPostsFrameChangedNotifications(true);
    let center = NSNotificationCenter::defaultCenter();
    // SAFETY: each method takes the one notification it is told with. An observer that is gone is no longer told, so nothing has to be taken
    // back. The window holds the keeper, which holds the window only weakly.
    unsafe {
        for name in [
            NSWindowDidResizeNotification,
            NSWindowDidExitFullScreenNotification,
        ] {
            center.addObserver_selector_name_object(
                &keeper,
                sel!(resized:),
                Some(name),
                Some(&window),
            );
        }
        center.addObserver_selector_name_object(
            &keeper,
            sel!(laidOut:),
            Some(NSViewFrameDidChangeNotification),
            Some(&bar),
        );
        objc_setAssociatedObject(
            owner.cast_mut().cast::<AnyObject>(),
            key,
            Retained::as_ptr(&keeper).cast_mut().cast::<AnyObject>(),
            OBJC_ASSOCIATION_RETAIN_NONATOMIC,
        );
    }
}

/// Whether the system draws its title bar, with the title in it, or only its buttons. The title still names the window in the
/// Window menu, in Mission Control and for screen readers.
///
/// Qt has a flag for the bar's ground (`Qt::NoTitleBarBackgroundHint`), which does nothing on a Mac with an Intel processor: there
/// Apple's `BOOL` has 8 bits, and the flag is the 24th (qcocoawindow.mm, `setWindowFlags`, 6.12).
pub fn draw(view: isize, shown: bool) {
    let Some(window) = window_of(view) else {
        return;
    };
    window.setTitlebarAppearsTransparent(!shown);
    window.setTitleVisibility(if shown {
        NSWindowTitleVisibility::Visible
    } else {
        NSWindowTitleVisibility::Hidden
    });
}

/// How high the system's title bar is over an ordinary window: 28 on macOS 15, 32 on macOS 26. 0 on another thread than the
/// first.
#[must_use]
pub fn height() -> f64 {
    let Some(main) = MainThreadMarker::new() else {
        return 0.0;
    };
    let content = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(400.0, 400.0));
    let style = NSWindowStyleMask::Titled
        | NSWindowStyleMask::Closable
        | NSWindowStyleMask::Miniaturizable
        | NSWindowStyleMask::Resizable;
    let whole = NSWindow::frameRectForContentRect_styleMask(content, style, main);
    whole.size.height - content.size.height
}

/// Does what the user has set for a double click on a title bar (System Settings, Desktop & Dock).
pub fn double_clicked(view: isize) {
    let Some(window) = window_of(view) else {
        return;
    };
    let set =
        NSUserDefaults::standardUserDefaults().stringForKey(ns_string!("AppleActionOnDoubleClick"));
    match set.map(|set| set.to_string()).as_deref() {
        Some("None") => {}
        Some("Minimize") => window.performMiniaturize(None),
        // "Maximize", nothing set, and "Fill", which has no call of its own.
        _ => window.performZoom(None),
    }
}
