//! asya-mail: a mail client for Linux with a Rust core and a Qt Quick interface.

// A program with windows: without this Windows opens a console beside them. What is written to standard output and
// standard error still goes where whoever starts Asya Mail sends it.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::process::ExitCode;

fn main() -> ExitCode {
    #[cfg(windows)]
    asya_mail_system::libraries::errors_are_told_by_us();
    #[cfg(windows)]
    if let Err(error) = asya_mail_system::libraries::only_ours_and_the_systems() {
        eprintln!("Asya Mail: libraries could still be loaded from other folders: {error}");
    }
    // Recorded before it is replaced, so that a process the application ever starts gets the
    // user's own value back (ARCHITECTURE.md §7).
    let launch = asya_mail::LaunchEnvironment::capture();
    choose_the_platform_theme();
    collect_garbage_in_one_go();
    lock_web_engine_environment();
    load_only_our_own_libraries();
    asya_mail::run(&launch)
}

/// Has Qt use the platform theme Asya Mail wants, whatever the environment says
/// ([`asya_mail::PLATFORM_THEME`]). Qt reads the variable when the application object is created.
#[allow(unsafe_code)]
fn choose_the_platform_theme() {
    // SAFETY: this runs first thing in `main`, while the process has a single thread, so nothing
    // reads or writes the environment at the same time.
    unsafe {
        match asya_mail::PLATFORM_THEME {
            Some(theme) => std::env::set_var(asya_mail::PLATFORM_THEME_VAR, theme),
            None => std::env::remove_var(asya_mail::PLATFORM_THEME_VAR),
        }
    }
}

/// Has QML's garbage collector take nothing from objects that are still there ([`asya_mail::GC_STEP`]). Qt reads the variable when its
/// engine is created.
#[allow(unsafe_code)]
fn collect_garbage_in_one_go() {
    // SAFETY: as above.
    unsafe { std::env::set_var(asya_mail::GC_STEP_VAR, asya_mail::GC_STEP) };
}

/// Gives the engine that shows HTML messages the environment it is safe in, whatever the user's says
/// ([`asya_mail::web_engine_environment`]). It reads it when it starts.
#[allow(unsafe_code)]
fn lock_web_engine_environment() {
    for (name, value) in asya_mail::web_engine_environment() {
        // SAFETY: as above.
        unsafe {
            match value {
                Some(value) => std::env::set_var(name, value),
                None => std::env::remove_var(name),
            }
        }
    }
}

/// Has Qt load its plugins and its engine from its own place alone ([`asya_mail::LIBRARY_VARIABLES`]). It reads them when the application
/// object is created and when the engine starts.
#[allow(unsafe_code)]
fn load_only_our_own_libraries() {
    for name in asya_mail::LIBRARY_VARIABLES {
        // SAFETY: as above.
        unsafe { std::env::remove_var(name) };
    }
}
