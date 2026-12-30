//! A file inside JSON, cut into pieces: the first byte says how large.

#![no_main]

use asya_mail_gmail::fuzzing;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Some((piece, body)) = data.split_first() {
        fuzzing::large_field(body, usize::from(*piece));
    }
});
