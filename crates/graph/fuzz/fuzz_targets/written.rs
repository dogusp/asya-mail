//! Any bytes as the answer to something the app changed: a batch, a draft, a category, a sender's
//! instruction, automatic replies, an upload.

#![no_main]

use asya_mail_graph::fuzzing;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|body: &[u8]| {
    fuzzing::written(body);
});
