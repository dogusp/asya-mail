//! Any bytes as the answers of a server: never a panic, always progress.

#![no_main]

use asya_mail_imap::fuzzing;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &[u8]| fuzzing::response(input));
