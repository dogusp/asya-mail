//! What the strip of accounts at the far left shows (DESIGN §3.49): all accounts, then each one with its letter and what is unread in its
//! Inbox. Plain Rust, tested without Qt.

use asya_mail_core::AccountId;

use super::mail_data::MailData;

/// More than this many are not counted in the strip.
const MOST: u32 = 99;

/// A row.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Row {
    /// `None` for all of them.
    pub(crate) account: Option<AccountId>,
    /// What stands in its circle; "All" in the first row.
    pub(crate) letter: String,
    /// How many are unread in its Inbox: "5", "99+", or nothing.
    pub(crate) badge: String,
    pub(crate) needs_sign_in: bool,
    /// It is the one that is shown.
    pub(crate) current: bool,
    /// The hint under the pointer.
    pub(crate) hint: String,
    pub(crate) spoken_name: String,
}

impl Row {
    pub(crate) fn kind(&self) -> &'static str {
        if self.account.is_some() {
            "account"
        } else {
            "all"
        }
    }
}

fn unread_words(unread: u32) -> String {
    if unread == 0 {
        String::new()
    } else {
        format!("{unread} unread")
    }
}

fn joined(parts: &[&str]) -> String {
    let parts: Vec<&str> = parts
        .iter()
        .copied()
        .filter(|part| !part.is_empty())
        .collect();
    parts.join(", ")
}

/// The first letter or number of what an account is called.
fn letter(name: &str) -> String {
    name.chars()
        .find(|sign| sign.is_alphanumeric())
        .map_or_else(|| "?".to_owned(), |sign| sign.to_uppercase().collect())
}

/// The rows. There are none until a second account is there: one has nothing to choose from.
pub(crate) fn rows(data: &MailData, chosen: Option<AccountId>) -> Vec<Row> {
    if data.accounts().len() < 2 {
        return Vec::new();
    }
    let alone = data.alone(chosen);
    let all = Row {
        letter: "All".to_owned(),
        current: alone.is_none(),
        hint: "All accounts".to_owned(),
        spoken_name: joined(&["All accounts", &unread_words(data.unread_everywhere())]),
        ..Row::default()
    };
    let one = |id: AccountId| {
        let name = data.name(id);
        let unread = data.inbox(id).map_or(0, |inbox| inbox.unread);
        let needs_sign_in = data.needs_sign_in(id);
        let state = match (needs_sign_in, data.has_password(id)) {
            (false, _) => unread_words(unread),
            (true, false) => "needs you to sign in again".to_owned(),
            (true, true) => "needs a new password".to_owned(),
        };
        let hint = joined(&[name, &data.address_under(id), &state]);
        Row {
            account: Some(id),
            letter: letter(name),
            badge: match unread {
                0 => String::new(),
                // The warning stands in its place.
                _ if needs_sign_in => String::new(),
                1..=MOST => unread.to_string(),
                _ => format!("{MOST}+"),
            },
            needs_sign_in,
            current: alone == Some(id),
            spoken_name: hint.clone(),
            hint,
        }
    };
    let ids = data.accounts().iter().map(|account| account.id);
    std::iter::once(all).chain(ids.map(one)).collect()
}

/// Where the account of row `from` goes when it is let go on row `to`: its position among the accounts. The first row is no account's.
pub(crate) fn position(rows: &[Row], from: i32, to: i32) -> Option<(AccountId, usize)> {
    let from = usize::try_from(from).ok()?;
    let to = usize::try_from(to).ok()?;
    let account = rows.get(from)?.account?;
    rows.get(to)?.account?;
    (from != to).then_some((account, to - 1))
}

#[cfg(test)]
mod tests {
    use asya_mail_core::{AccountKind, Activity, Event, FolderRole, SyncStatus};

    use super::super::mail_data::tests::{account, activity, favourites, folder, sync, tree};
    use super::*;

    fn unread(data: &mut MailData, account: &asya_mail_core::AccountSummary, id: i64, unread: u32) {
        data.apply(&tree(
            account,
            vec![folder(id, "Inbox", FolderRole::Inbox, unread)],
        ));
    }

    #[test]
    fn one_account_has_no_strip() {
        let mut data = MailData::default();
        assert_eq!(rows(&data, None), []);
        let work = account(AccountKind::WorkOrSchool, "alex@example.com");
        data.apply(&Event::Accounts(vec![work.clone()]));
        assert_eq!(rows(&data, None), []);
        assert_eq!(rows(&data, Some(work.id)), [], "chosen before or not");
    }

    #[test]
    fn each_account_has_its_letter_and_what_is_unread() {
        let work = account(AccountKind::WorkOrSchool, "alex@example.com");
        let home = account(AccountKind::Personal, "alex@example.org");
        let mut data = MailData::default();
        data.apply(&Event::Accounts(vec![work.clone(), home.clone()]));
        // Their folders are not here yet.
        assert!(rows(&data, None).iter().all(|row| row.badge.is_empty()));
        unread(&mut data, &work, 1, 5);
        unread(&mut data, &home, 2, 0);
        data.apply(&favourites(Vec::new()));
        let shown = rows(&data, None);
        let texts: Vec<(&str, &str, &str, bool)> = shown
            .iter()
            .map(|row| {
                (
                    row.kind(),
                    row.letter.as_str(),
                    row.badge.as_str(),
                    row.current,
                )
            })
            .collect();
        assert_eq!(
            texts,
            [
                ("all", "All", "", true),
                ("account", "W", "5", false),
                ("account", "P", "", false)
            ]
        );
        assert_eq!(shown[0].spoken_name, "All accounts, 10 unread");
        assert_eq!(shown[0].hint, "All accounts");
        assert_eq!(shown[1].hint, "Work, alex@example.com, 5 unread");
        assert_eq!(shown[2].spoken_name, "Personal, alex@example.org");

        let alone = rows(&data, Some(home.id));
        let current: Vec<bool> = alone.iter().map(|row| row.current).collect();
        assert_eq!(current, [false, false, true]);
        // One that is gone: all of them are shown.
        assert!(rows(&data, Some(AccountId::random()))[0].current);

        unread(&mut data, &work, 1, 99);
        assert_eq!(rows(&data, None)[1].badge, "99");
        unread(&mut data, &work, 1, 100);
        let many = &rows(&data, None)[1];
        assert_eq!(many.badge, "99+");
        assert_eq!(many.hint, "Work, alex@example.com, 100 unread");
    }

    #[test]
    fn an_account_that_has_to_sign_in_says_so_in_place_of_its_number() {
        let work = account(AccountKind::WorkOrSchool, "alex@example.com");
        let mut server = account(AccountKind::MailServer, "club@example.org");
        server.server = Some("imap.example.org".to_owned());
        let mut data = MailData::default();
        data.apply(&Event::Accounts(vec![work.clone(), server.clone()]));
        unread(&mut data, &work, 1, 5);
        for one in [&work, &server] {
            data.apply(&sync(
                one,
                SyncStatus {
                    ..activity(Activity::NeedsSignIn)
                },
            ));
        }
        let shown = rows(&data, None);
        assert!(shown[1].needs_sign_in && shown[1].badge.is_empty());
        assert_eq!(
            shown[1].hint,
            "Work, alex@example.com, needs you to sign in again"
        );
        // It goes by its address, which is said once.
        assert_eq!(shown[2].letter, "C");
        assert_eq!(shown[2].hint, "club@example.org, needs a new password");
    }

    #[test]
    fn letters_are_the_first_that_can_be_read() {
        assert_eq!(letter("work"), "W");
        assert_eq!(letter("  “élan”"), "É");
        assert_eq!(letter("1st"), "1");
        assert_eq!(letter("田中"), "田");
        assert_eq!(letter("…"), "?");
    }

    #[test]
    fn an_account_moves_among_the_accounts_only() {
        let work = account(AccountKind::WorkOrSchool, "alex@example.com");
        let home = account(AccountKind::Personal, "alex@example.org");
        let mut data = MailData::default();
        data.apply(&Event::Accounts(vec![work.clone(), home.clone()]));
        let rows = rows(&data, None);
        assert_eq!(position(&rows, 1, 2), Some((work.id, 1)));
        assert_eq!(position(&rows, 2, 1), Some((home.id, 0)));
        for (from, to) in [(1, 1), (0, 1), (1, 0), (-1, 1), (1, -1), (1, 3), (3, 1)] {
            assert_eq!(position(&rows, from, to), None, "{from} {to}");
        }
    }
}
