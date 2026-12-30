//! Any bytes as the answer to `EHLO`.

#![no_main]

use asya_mail_smtp::fuzzing;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &[u8]| fuzzing::ehlo(input));
