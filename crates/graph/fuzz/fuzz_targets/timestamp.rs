//! Any text as a Graph date: never a panic, and a date read is written back the same way.

#![no_main]

use asya_mail_graph::fuzzing;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &str| fuzzing::timestamp(text));
