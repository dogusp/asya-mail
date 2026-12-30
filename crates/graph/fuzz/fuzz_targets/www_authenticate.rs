//! Any `WWW-Authenticate` header value, read for a Conditional Access claims challenge.

#![no_main]

use asya_mail_graph::fuzzing;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|value: &[u8]| fuzzing::www_authenticate(value));
