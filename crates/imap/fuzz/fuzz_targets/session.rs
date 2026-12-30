//! Any bytes as a conversation: cut into portions of any size it says the same as whole.

#![no_main]

use asya_mail_imap::fuzzing;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: (Vec<u8>, &[u8])| fuzzing::session(&input.0, input.1));
