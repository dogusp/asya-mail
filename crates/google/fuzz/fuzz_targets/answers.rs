//! Any JSON value as an event, a calendar and a contact.

#![no_main]

use asya_mail_google::fuzzing;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &str| {
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(text) {
        fuzzing::answers(&value);
    }
});
