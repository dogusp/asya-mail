//! Any text typed as the directory (tenant): never a panic, and what is accepted is a URL path
//! segment made of safe characters that reads back to the same tenant.

#![no_main]

use asya_mail_auth::fuzzing;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &str| fuzzing::tenant(text));
