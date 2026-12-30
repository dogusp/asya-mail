//! Any text as a link Graph handed back: the client follows it with the access token only when
//! it is Microsoft Graph's own address (`https`, `graph.microsoft.com`, port 443, under `/v1.0/`,
//! no credentials or fragment).

#![no_main]

use asya_mail_graph::fuzzing;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &str| fuzzing::link(text));
