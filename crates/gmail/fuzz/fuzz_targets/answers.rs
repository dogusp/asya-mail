//! Any JSON value as a message, its content, or a page of the history.

#![no_main]

use asya_mail_gmail::fuzzing;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &str| {
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(text) {
        fuzzing::answers(&value);
    }
});
