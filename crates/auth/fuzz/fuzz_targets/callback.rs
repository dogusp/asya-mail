//! Any request path and query to the loopback listener: never a panic, a code is accepted only on
//! `/` with this sign-in's state, and an error's text is cleaned.

#![no_main]

use asya_mail_auth::fuzzing;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: (&str, Option<&str>)| fuzzing::callback(input.0, input.1));
