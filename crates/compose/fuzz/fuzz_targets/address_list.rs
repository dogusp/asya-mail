//! Any text in a recipient field is read, and what was understood reads back as itself.
#![no_main]

use asya_mail_compose::{RecipientEntry, is_complete, parse_address_list};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &str| {
    let _ = is_complete(text);
    let list = parse_address_list(text);
    let recipients = list.entries.iter().filter_map(RecipientEntry::recipient);
    let written = recipients
        .clone()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("; ");
    let again = parse_address_list(&written).entries;
    assert!(
        again
            .iter()
            .filter_map(RecipientEntry::recipient)
            .eq(recipients)
    );
    assert!(again.iter().all(|entry| entry.recipient().is_some()));
});
