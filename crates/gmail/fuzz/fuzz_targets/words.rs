//! Any text as an error answer, `Retry-After`, the browser's answer or a client's file.

#![no_main]

use asya_mail_gmail::fuzzing;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &str| fuzzing::words(text));
