//! Any body of a `200` from the token endpoint: never a panic, and accepted tokens are not empty
//! and expire after the request, within a week.

#![no_main]

use asya_mail_auth::fuzzing;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|body: &[u8]| fuzzing::token_success(body));
