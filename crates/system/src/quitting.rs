//! What a Mac is answered when it asks the program to end: the Dock's "Quit", logging out, switching the Mac off, another program.
//!
//! `AppKit` passes the question to Qt, which always answers "cancelled" and then ends by itself (`applicationShouldTerminate` in
//! qcocoaapplicationdelegate.mm, 6.12). Whoever asked takes that for a refusal. So the question is answered here, with what is true.

// Apple's events are told to a class of our own, by a selector.
#![allow(unsafe_code)]

use std::cell::OnceCell;

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol};
use objc2::{DefinedClass as _, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::NSApplicationDidFinishLaunchingNotification;
use objc2_foundation::{
    NSAppleEventDescriptor, NSAppleEventManager, NSNotification, NSNotificationCenter,
};

/// Four letters, as Apple names events and their parts.
const fn code(letters: [u8; 4]) -> u32 {
    u32::from_be_bytes(letters)
}

/// `kCoreEventClass` and `kAEQuitApplication`.
const QUIT: (u32, u32) = (code(*b"aevt"), code(*b"quit"));
/// `keyErrorNumber`: an answer without it says that all went well.
const ERROR: u32 = code(*b"errn");
/// `userCanceledErr`, what `AppKit` itself answers for a program that stays.
const CANCELLED: i32 = -128;

/// Ends the program, and says whether it does.
type End = Box<dyn Fn() -> bool>;

define_class!(
    // SAFETY: NSObject asks nothing of its subclasses, and the class has no `Drop` of its own.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "AsyaMailQuitting"]
    #[ivars = End]
    struct Quitting;

    unsafe impl NSObjectProtocol for Quitting {}

    impl Quitting {
        #[unsafe(method(quit:withReplyEvent:))]
        fn quit(&self, _asked: &NSAppleEventDescriptor, reply: &NSAppleEventDescriptor) {
            answer(reply, (self.ivars())());
        }

        #[unsafe(method(launched:))]
        fn launched(&self, _what: &NSNotification) {
            self.hear();
        }
    }
);

impl Quitting {
    fn hear(&self) {
        let (class, id) = QUIT;
        // SAFETY: the selector is ours and takes the two events that a handler is given; class and number are `FourCharCode`s. The manager
        // doesn't hold its handler: it lives as long as the thread.
        unsafe {
            let () = msg_send![
                &*NSAppleEventManager::sharedAppleEventManager(),
                setEventHandler: self,
                andSelector: sel!(quit:withReplyEvent:),
                forEventClass: class,
                andEventID: id,
            ];
        }
    }
}

/// Writes into `reply` whether the program ends.
fn answer(reply: &NSAppleEventDescriptor, ends: bool) {
    if ends {
        return;
    }
    let number = NSAppleEventDescriptor::descriptorWithInt32(CANCELLED);
    // SAFETY: a descriptor and a `FourCharCode`, as Apple declares it.
    unsafe {
        let () = msg_send![reply, setParamDescriptor: &*number, forKeyword: ERROR];
    }
}

thread_local! {
    static QUITTING: OnceCell<Retained<Quitting>> = const { OnceCell::new() };
}

/// From now on `end` is asked when the Mac wants the program to end. Once, on the main thread.
pub fn answer_with(end: End) {
    let Some(main) = MainThreadMarker::new() else {
        tracing::error!("who asks the program to end can only be answered on the main thread");
        return;
    };
    let quitting = Quitting::alloc(main).set_ivars(end);
    // SAFETY: NSObject's `init` takes nothing and gives the object back.
    let quitting: Retained<Quitting> = unsafe { msg_send![super(quitting), init] };
    quitting.hear();
    // AppKit puts its own answer there while it finishes launching, which may still be to come.
    // SAFETY: the method takes the one notification it is told with, and the object lives as long as the thread.
    unsafe {
        NSNotificationCenter::defaultCenter().addObserver_selector_name_object(
            &quitting,
            sel!(launched:),
            Some(NSApplicationDidFinishLaunchingNotification),
            None::<&AnyObject>,
        );
    }
    QUITTING.with(|kept| {
        let _ = kept.set(quitting);
    });
}

#[cfg(test)]
mod tests {
    use objc2::class;

    use super::*;

    /// The number in an answer, 0 without one.
    fn answered(ends: bool) -> i32 {
        // SAFETY: as Apple declares both; no target is allowed, and -1 and 0 are "any" and "none".
        unsafe {
            let reply: Retained<NSAppleEventDescriptor> = msg_send![
                class!(NSAppleEventDescriptor),
                appleEventWithEventClass: code(*b"aevt"),
                eventID: code(*b"ansr"),
                targetDescriptor: None::<&NSAppleEventDescriptor>,
                returnID: -1_i16,
                transactionID: 0_i32,
            ];
            answer(&reply, ends);
            let number: Option<Retained<NSAppleEventDescriptor>> =
                msg_send![&*reply, paramDescriptorForKeyword: ERROR];
            number.map_or(0, |number| number.int32Value())
        }
    }

    #[test]
    fn only_a_refusal_is_answered_as_one() {
        assert_eq!(answered(true), 0);
        assert_eq!(answered(false), CANCELLED);
    }
}
