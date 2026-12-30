//! Any `Retry-After` header value: never a panic, never a wait beyond a day.

#![no_main]

use asya_mail_graph::fuzzing;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|value: &[u8]| fuzzing::retry_after(value));
