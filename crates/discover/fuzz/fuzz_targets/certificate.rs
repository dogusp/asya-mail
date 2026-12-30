//! Any bytes as a certificate whose signer is shown.

#![no_main]

use asya_mail_discover::fuzzing;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &[u8]| fuzzing::certificate(input));
