//! The pictures of the README, the release page and the guide: the app on a desk of its own ([`desk`]) with a mailbox, a calendar and
//! contacts that are made up from beginning to end, everybody in it at example.com. Nothing is compared, so it runs only when asked for:
//!
//! ```bash
//! ASYA_MAIL_PICTURES=<folder> ASYA_MAIL_THEME=dark cargo test -p Asya Mail --test showcase -- --ignored
//! ```

// The desk is a Linux desktop of its own: D-Bus, X11 or Wayland, and a Secret Service.
#![cfg(target_os = "linux")]
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

mod desk;

use asya_mail_model::{Day, Timestamp};
use desk::fake::MAIN_FOLDER;
use desk::{Answer, App, Desk, choose_microsoft, first_sign_in, keysym, open_accounts};
use serde_json::{Value, json};

const HOUR: i64 = 3_600_000;

const fn key(letter: u8) -> u32 {
    letter as u32
}

/// What Graph writes for a time.
fn written(millis: i64) -> String {
    let day = Day::from_epoch_days(millis.div_euclid(24 * HOUR)).unwrap();
    let minutes = millis.rem_euclid(24 * HOUR) / 60_000;
    format!("{day}T{:02}:{:02}:00", minutes / 60, minutes % 60)
}

/// Monday of this week at midnight, where the app is: there it is between 12 and 13 ([`Desk::app_at_noon`]).
fn monday() -> i64 {
    let now = Timestamp::now().unix_millis();
    let ahead = 12 - now.div_euclid(HOUR).rem_euclid(24);
    let today = (now + ahead * HOUR).div_euclid(24 * HOUR);
    // The first day of 1970 was a Thursday.
    let weekday = (today + 3).rem_euclid(7);
    (today - weekday) * 24 * HOUR - ahead * HOUR
}

struct Mail {
    name: &'static str,
    subject: &'static str,
    minutes_ago: i64,
    unread: bool,
    flagged: bool,
    category: Option<&'static str>,
    text: &'static str,
}

const MAILS: [Mail; 11] = [
    Mail {
        name: "Mara Lindqvist",
        subject: "Workshop in Lisbon: the plan so far",
        minutes_ago: 14,
        unread: false,
        flagged: true,
        category: Some("Project"),
        text: "<p>Hello Alex,</p><p>the venue has confirmed <b>14 to 16 April</b>, and it has room for all thirty of us. This is where we stand:</p>\
               <ul><li>The hotel is around the corner, five minutes on foot</li><li>Two rooms for the groups, both with daylight</li>\
               <li>Dinner on the first evening is by the river</li></ul>\
               <p>What I still need from you is the list of speakers. Could you send it by Thursday? Then I can print the programme before the holidays.</p>\
               <p>Kind regards<br>Mara</p>",
    },
    Mail {
        name: "Tom Becker",
        subject: "Budget for the first quarter",
        minutes_ago: 41,
        unread: true,
        flagged: false,
        category: Some("Finance"),
        text: "<p>Hello Alex, the numbers are in. Travel is a little higher than planned, everything else is on track.</p>",
    },
    Mail {
        name: "Priya Raman",
        subject: "Photos from the summer party",
        minutes_ago: 95,
        unread: true,
        flagged: false,
        category: None,
        text: "<p>I finally sorted them. The one by the lake is my favourite!</p>",
    },
    Mail {
        name: "Lena Fischer",
        subject: "New draft of the cover",
        minutes_ago: 150,
        unread: false,
        flagged: false,
        category: Some("Project"),
        text: "<p>I took your notes in: calmer colours, and the title has more room now.</p>",
    },
    Mail {
        name: "Riverside Library",
        subject: "Two books are due on Friday",
        minutes_ago: 210,
        unread: false,
        flagged: false,
        category: None,
        text: "<p>You can keep them two weeks longer if nobody is waiting for them.</p>",
    },
    Mail {
        name: "Mateo Silva",
        subject: "Lunch next week?",
        minutes_ago: 1_500,
        unread: true,
        flagged: false,
        category: None,
        text: "<p>I am in town from Tuesday to Thursday. The place at the market again?</p>",
    },
    Mail {
        name: "Jonas Weber",
        subject: "Minutes of the design review",
        minutes_ago: 1_620,
        unread: false,
        flagged: false,
        category: Some("Project"),
        text: "<p>Three points are open, and all of them have an owner. Please correct what I got wrong.</p>",
    },
    Mail {
        name: "Example Rail",
        subject: "Your tickets to Lisbon",
        minutes_ago: 1_810,
        unread: false,
        flagged: true,
        category: Some("Travel"),
        text: "<p>Your seats are in coach 7, by the window. Have a good journey.</p>",
    },
    Mail {
        name: "Sam Lee",
        subject: "Thank you for yesterday",
        minutes_ago: 3_000,
        unread: false,
        flagged: false,
        category: None,
        text: "<p>It was a lovely evening. The recipe is below, as promised.</p>",
    },
    Mail {
        name: "Nora Haddad",
        subject: "Contract for the new office",
        minutes_ago: 3_300,
        unread: false,
        flagged: false,
        category: Some("Finance"),
        text: "<p>The landlord agrees to both changes. We can sign whenever it suits you.</p>",
    },
    Mail {
        name: "Garden Club",
        subject: "Winter programme",
        minutes_ago: 4_500,
        unread: false,
        flagged: false,
        category: None,
        text: "<p>Everybody is welcome, also without a garden.</p>",
    },
];

fn address(name: &str) -> String {
    let first = name.split(' ').next().unwrap();
    format!("{}@example.com", first.to_lowercase())
}

fn fill(desk: &Desk) {
    let mut mailbox = desk.graph.mailbox();
    for id in mailbox.messages.keys().cloned().collect::<Vec<_>>() {
        mailbox.delete(&id);
    }
    for (id, parent, name) in [
        ("f-projects", "root", "Projects"),
        ("f-lisbon", "f-projects", "Workshop in Lisbon"),
        ("f-travel", "root", "Travel"),
        ("f-invoices", "root", "Invoices"),
    ] {
        let parent = if parent == "root" {
            mailbox.folders["f-inbox"].parent.clone()
        } else {
            parent.to_owned()
        };
        mailbox.add_folder(id, &parent);
        mailbox.change_folder(id, |folder| name.clone_into(&mut folder.name));
    }
    mailbox.categories = [
        ("Project", "preset7"),
        ("Finance", "preset4"),
        ("Travel", "preset1"),
    ]
    .iter()
    .map(|(name, colour)| {
        (
            format!("id-{name}"),
            (*name).to_owned(),
            (*colour).to_owned(),
        )
    })
    .collect();
    let now = Timestamp::now().unix_millis();
    for (at, mail) in MAILS.iter().enumerate() {
        let id = format!("mail-{at}");
        let received = u32::try_from(10_000 - mail.minutes_ago).unwrap();
        mailbox.add_message(&id, "f-inbox", received);
        let message = mailbox.messages.get_mut(&id).unwrap();
        mail.subject.clone_into(&mut message.subject);
        message.read = !mail.unread;
        if mail.flagged {
            "flagged".clone_into(&mut message.flag);
        }
        message.categories = mail.category.iter().map(|one| (*one).to_owned()).collect();
        let who = json!({"emailAddress": {"name": mail.name, "address": address(mail.name)}});
        let mut words = String::new();
        let mut inside = false;
        for letter in mail.text.chars() {
            match letter {
                '<' => inside = true,
                '>' => {
                    inside = false;
                    words.push(' ');
                }
                _ if !inside => words.push(letter),
                _ => {}
            }
        }
        let preview = words.split_whitespace().collect::<Vec<_>>().join(" ");
        for (name, value) in [
            ("from", who.clone()),
            ("sender", who),
            ("bodyPreview", json!(preview)),
            (
                "receivedDateTime",
                json!(format!("{}Z", written(now - mail.minutes_ago * 60_000))),
            ),
            (
                "body",
                json!({"contentType": "html", "content": format!("<html><body>{}</body></html>", mail.text)}),
            ),
        ] {
            message.properties.insert(name.to_owned(), value);
        }
    }
    drop(mailbox);
    fill_calendar(desk);
    fill_contacts(desk);
}

fn fill_calendar(desk: &Desk) {
    let mut mailbox = desk.graph.mailbox();
    let book = mailbox.calendar();
    book.add_calendar("c-team", "Team", "me@example.com", true);
    book.add_calendar("c-home", "Home", "me@example.com", true);
    let monday = monday();
    let time = |day: i64, minutes: i64| json!({"dateTime": written(monday + day * 24 * HOUR + minutes * 60_000), "timeZone": "UTC"});
    // Day of the week, from, for how long (in minutes), title, place, calendar.
    for (day, from, long, title, place, calendar) in [
        (0, 540, 30, "Weekly stand-up", "Room 4", "c-team"),
        (0, 660, 60, "One to one with Mara", "", "c-main"),
        (0, 840, 90, "Budget check", "Room 2", "c-main"),
        (1, 570, 90, "Design review", "Studio", "c-team"),
        (1, 750, 60, "Lunch with Mateo", "The market", "c-home"),
        (1, 900, 60, "Call with the venue", "", "c-main"),
        (2, 540, 30, "Weekly stand-up", "Room 4", "c-team"),
        (2, 600, 120, "Workshop preparation", "Room 1", "c-main"),
        (2, 960, 60, "Piano lesson", "", "c-home"),
        (3, 600, 60, "Interview", "Room 3", "c-main"),
        (3, 780, 90, "Planning for spring", "Room 1", "c-team"),
        (3, 810, 60, "Dentist", "", "c-home"),
        (4, 540, 30, "Weekly stand-up", "Room 4", "c-team"),
        (4, 630, 90, "Demo", "Main hall", "c-team"),
        (4, 840, 60, "Notes and planning", "", "c-main"),
    ] {
        // The weeks around this one have some of it too.
        for week in -4..=5 {
            if week == 0 || title == "Weekly stand-up" || (day * 7 + from / 30 + week) % 3 == 0 {
                let day = day + week * 7;
                book.put(
                    calendar,
                    &json!({
                        "subject": title, "location": {"displayName": place}, "showAs": "busy",
                        "start": time(day, from), "end": time(day, from + long),
                    }),
                );
            }
        }
    }
    // Something is still to come today, whichever day it is.
    let today = (Timestamp::now().unix_millis() - monday).div_euclid(24 * HOUR);
    book.put(
        "c-home",
        &json!({
            "subject": "Dinner with Sam", "location": {"displayName": "The market"}, "showAs": "busy",
            "start": time(today, 1_140), "end": time(today, 1_260),
        }),
    );
    let first = |day: i64| {
        let days = monday.div_euclid(24 * HOUR)
            + i64::from(monday.rem_euclid(24 * HOUR) >= 12 * HOUR)
            + day;
        json!({"dateTime": format!("{}T00:00:00", Day::from_epoch_days(days).unwrap()), "timeZone": "UTC"})
    };
    book.put(
        "c-team",
        &json!({"subject": "Release week", "isAllDay": true, "showAs": "free", "start": first(2), "end": first(5)}),
    );
}

fn fill_contacts(desk: &Desk) {
    let mut mailbox = desk.graph.mailbox();
    let contacts = mailbox.contacts();
    for (name, work, title, phone) in [
        (
            "Jonas Weber",
            "Example Studio",
            "Developer",
            "+49 170 555 0101",
        ),
        (
            "Lena Fischer",
            "Example Studio",
            "Designer",
            "+49 170 555 0142",
        ),
        (
            "Mara Lindqvist",
            "Example Events",
            "Programme lead",
            "+46 70 555 0118",
        ),
        ("Mateo Silva", "", "", "+351 91 555 0177"),
        (
            "Nora Haddad",
            "Example Estates",
            "Lawyer",
            "+44 7700 900 142",
        ),
        (
            "Priya Raman",
            "Example Studio",
            "Research",
            "+44 7700 900 163",
        ),
        ("Sam Lee", "", "", ""),
        (
            "Tom Becker",
            "Example Studio",
            "Finance",
            "+49 170 555 0125",
        ),
    ] {
        let (first, last) = name.split_once(' ').unwrap();
        contacts.put(
            MAIN_FOLDER,
            &json!({
                "displayName": name, "givenName": first, "surname": last, "companyName": work, "jobTitle": title,
                "mobilePhone": phone,
                "emailAddresses": [{"name": name, "address": address(name)}],
            }),
        );
    }
}

fn fill_rules(desk: &Desk) {
    let mut mailbox = desk.graph.mailbox();
    for (name, conditions, actions) in [
        (
            "Library",
            json!({"senderContains": ["riverside"]}),
            json!({"moveToFolder": "f-projects"}),
        ),
        (
            "Tickets",
            json!({"subjectContains": ["tickets"]}),
            json!({"moveToFolder": "f-travel", "stopProcessingRules": true}),
        ),
        (
            "Invoices",
            json!({"subjectContains": ["invoice"]}),
            json!({"moveToFolder": "f-invoices"}),
        ),
    ] {
        let rule: Value =
            json!({"displayName": name, "conditions": conditions, "actions": actions});
        mailbox.rules().put(&rule);
    }
}

/// What `App::type_text` types, and capitals, spaces and commas.
fn write(app: &App, text: &str) {
    for letter in text.chars() {
        let small = u32::from(letter.to_ascii_lowercase());
        if letter.is_ascii_uppercase() {
            app.press(&[keysym::SHIFT, small]);
        } else {
            app.press(&[small]);
        }
    }
}

fn choose(app: &mut App, view: u8) {
    app.press(&[keysym::CONTROL, keysym::ALT, key(view)]);
}

#[test]
#[ignore = "takes pictures for the README and the release page; compares nothing"]
fn the_pictures_of_a_release() {
    let theme = std::env::var("ASYA_MAIL_THEME").unwrap_or_else(|_| "light".to_owned());
    let Some(desk) = Desk::new() else {
        return;
    };
    fill(&desk);
    fill_rules(&desk);
    let mut app = desk.app_at_noon();
    let picture = |name: &str| desk.picture(&format!("{name}-{theme}"));
    // What the log says of it is waited for by the sign-in.
    std::thread::sleep(std::time::Duration::from_secs(8));
    picture("first-start");
    first_sign_in(&desk, &mut app);
    app.press(&[keysym::HOME]);
    app.expect("message shown");
    // The toast of the new account goes, and the calendar and the contacts are read.
    std::thread::sleep(std::time::Duration::from_secs(12));
    picture("main-window");

    app.press(&[keysym::CONTROL, keysym::SHIFT, key(b'p')]);
    app.expect("focus moved item=");
    app.type_text("arch");
    picture("command-palette");
    app.press(&[keysym::ESCAPE]);
    app.focus("messageList");

    app.press(&[keysym::CONTROL, key(b'k')]);
    app.expect("focus moved item=");
    app.type_text("rules");
    std::thread::sleep(std::time::Duration::from_secs(1));
    app.press(&[keysym::RETURN]);
    std::thread::sleep(std::time::Duration::from_secs(3));
    picture("rules");
    for _ in 0..2 {
        app.press(&[keysym::ESCAPE]);
    }
    app.focus("messageList");

    app.press(&[keysym::CONTROL, key(b'2')]);
    app.focus("calendarHours");
    picture("calendar-work-week");
    choose(&mut app, b'4');
    app.focus("calendarMonth");
    picture("calendar-month");

    app.press(&[keysym::CONTROL, key(b'3')]);
    app.expect("focus moved item=");
    // Microsoft is asked for them in the browser.
    desk.answers.lock().unwrap().push(Answer::Contacts);
    app.keys.as_ref().unwrap().click((433, 466));
    app.expect("contacts shown state=\"ready\"");
    std::thread::sleep(std::time::Duration::from_secs(2));
    app.press(&[keysym::HOME]);
    app.press(&[keysym::DOWN]);
    app.press(&[keysym::DOWN]);
    picture("contacts");
    app.press(&[keysym::CONTROL, key(b'1')]);
    app.focus("messageList");

    // An answer above the message it answers.
    app.press(&[keysym::CONTROL, key(b'r')]);
    app.expect("focus moved item=");
    std::thread::sleep(std::time::Duration::from_secs(1));
    write(
        &app,
        "Hello Mara, that sounds wonderful. You have the list of speakers by Wednesday.",
    );
    picture("answer");
    app.quit();
}

#[test]
#[ignore = "takes a picture for the guide and the release page; compares nothing"]
fn the_picture_of_two_accounts() {
    let theme = std::env::var("ASYA_MAIL_THEME").unwrap_or_else(|_| "light".to_owned());
    let Some(desk) = Desk::new() else {
        return;
    };
    fill(&desk);
    let mut app = desk.app_at_noon();
    first_sign_in(&desk, &mut app);
    open_accounts(&mut app);
    desk.person.store(1, std::sync::atomic::Ordering::SeqCst);
    app.press(&[keysym::TAB]);
    app.press(&[keysym::TAB]);
    app.focus("addAccount");
    app.press(&[keysym::RETURN]);
    choose_microsoft(&mut app);
    app.expect("accounts shown count=2");
    app.expect("sign-in finished with_account=true");
    app.focus("accountList");
    app.press(&[keysym::ESCAPE]);
    app.focus("messageList");
    app.press(&[keysym::HOME]);
    app.expect("message shown");
    // The pointer rests where nothing answers to it.
    app.keys.as_ref().unwrap().click((980, 690));
    // The toast of the new account goes.
    std::thread::sleep(std::time::Duration::from_secs(12));
    desk.picture(&format!("accounts-{theme}"));
    app.quit();
}
