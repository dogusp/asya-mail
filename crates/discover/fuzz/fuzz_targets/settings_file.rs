//! Any bytes as a domain's settings file: whatever is taken from it is a host a stranger may name, with
//! encryption, and a user name that can be sent.

#![no_main]

use asya_mail_discover::fuzzing;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &[u8]| fuzzing::settings_file(input));
