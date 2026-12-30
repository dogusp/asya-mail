//! Any body of an error from the token endpoint, at every stage: never a panic, and what is kept
//! of Microsoft's text is short, on its lines, and free of control and invisible characters.

#![no_main]

use asya_mail_auth::fuzzing;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|body: &[u8]| fuzzing::token_error(body));
