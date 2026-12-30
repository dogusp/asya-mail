//! The agenda from what the core shows: its rows, its pages, the chosen row and what is brought on screen. The day is Thursday
//! 17 December 2026, 10:00.

use asya_mail_core::calendar::{AgendaDays, NextStart, NowLine, Overlapped, Room, Saving, Title};
use asya_mail_core::{AccountId, AccountKind, AccountTrouble, LinkText, MeetingService, Timestamp};
use proptest::prelude::*;

use super::super::calendar_rows::tests::{day, row, shown, wall};
use super::super::list_rows::{Step, plan};
use super::super::mail_data::tests::account;
use super::super::when::tests::{NOW, american, calendar};
use super::*;

const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

fn at(after: i64) -> Timestamp {
    Timestamp::from_unix_millis(NOW + after)
}

/// The account all events of a test are of.
fn work() -> AccountId {
    row(0, "", timed(0)).account
}

/// Half an hour, from `after` now on.
fn timed(after: i64) -> OccurrenceTime {
    OccurrenceTime::Timed(at(after), at(after + 30 * MINUTE))
}

/// The key of the event with this title: the same in every view.
fn id(title: &str) -> EventKey {
    EventKey::Stored {
        event: asya_mail_core::calendar::EventId::from_raw(
            title.bytes().fold(7, |number, byte| {
                (number * 31 + i64::from(byte)) % 1_000_003
            }),
        )
        .expect("a number"),
        occurrence: None,
    }
}

fn event(title: &str, time: OccurrenceTime) -> EventRow {
    EventRow {
        key: id(title),
        ..row(0, title, time)
    }
}

fn meeting(title: &str, after: i64) -> EventRow {
    event(title, timed(after))
}

/// From `first` December until before `until`.
fn whole(title: &str, first: u8, until: u8) -> EventRow {
    event(title, OccurrenceTime::AllDay(day(first), day(until)))
}

/// The eight days from `first` December on, as the core tells them: today always, the others when they have something.
fn agenda(first: u8, rows: Vec<EventRow>) -> ShownView {
    let on: Vec<Day> = (0..8).map(|after| day(first).plus(after)).collect();
    let listed = |shown: Day| {
        let mut listed = ListedDay {
            day: shown,
            all_day: Vec::new(),
            timed: Vec::new(),
        };
        let (from, until) = (wall().start_of(shown), wall().start_of(shown.plus(1)));
        for (place, row) in rows.iter().enumerate() {
            match row.time {
                OccurrenceTime::AllDay(first, end) if first <= shown && shown < end => {
                    listed.all_day.push(place);
                }
                OccurrenceTime::Timed(start, end) if start < until && end > from => {
                    listed.timed.push(place);
                }
                _ => {}
            }
        }
        listed
    };
    let days: Vec<ListedDay> = on
        .iter()
        .map(|day| listed(*day))
        .filter(|one| one.day == day(17) || !one.all_day.is_empty() || !one.timed.is_empty())
        .collect();
    let today = days.iter().find(|one| one.day == day(17));
    let begun = today.map_or(0, |today| {
        let has_begun = |place: &&usize| rows[**place].phase != EventPhase::Ahead;
        today.timed.iter().filter(has_begun).count()
    });
    ShownView {
        title: Title::AgendaFrom(day(first)),
        body: ViewBody::Agenda(AgendaDays { days, begun }),
        ..shown(View::Agenda, &on, rows, Room::Lines(5))
    }
}

/// With these numbers: how many meetings, in how many minutes the next one begins, and when.
fn holds(meetings: usize, starts_in: Option<u8>, next: Option<(i64, u8)>) -> Event {
    Event::Calendar(CalendarEvent::Today(Some(Today {
        meetings,
        starts_in,
        next: next.map(|(after, ahead)| NextStart {
            at: at(after),
            ahead,
        }),
    })))
}

/// The object, without Qt.
struct Run {
    view: AgendaView,
    calendar: Calendar,
    rows: Vec<Row>,
    did: Vec<Effect>,
}

impl Run {
    /// On screen.
    fn new(first: ShownView) -> Self {
        let mut run = Self::hidden();
        run.show();
        run.told(first);
        run
    }

    fn hidden() -> Self {
        Self {
            view: AgendaView::default(),
            calendar: calendar(NOW),
            rows: Vec::new(),
            did: Vec::new(),
        }
    }

    fn with(&mut self, call: impl FnOnce(&mut AgendaView, &Calendar, &Wall)) {
        call(&mut self.view, &self.calendar, &wall());
        let new = self.view.rows(&self.calendar, &wall());
        let changes = plan(&self.rows, &new, |row| row.key.clone());
        replay(&mut self.rows, changes);
        assert_eq!(self.rows, new);
        self.did.extend(self.view.take_effects());
    }

    fn hears(&mut self, event: &Event) {
        self.with(|view, calendar, wall| {
            view.apply(event, calendar, wall);
        });
    }

    fn told(&mut self, view: ShownView) {
        self.hears(&Event::Calendar(CalendarEvent::Shown(Box::new(view))));
    }

    fn show(&mut self) {
        self.with(|view, calendar, wall| {
            view.set_open(true);
            view.set_shown(true, calendar, wall);
        });
    }

    fn open_at(&mut self, title: &str) {
        self.with(|view, calendar, wall| view.open_at(id(title), calendar, wall));
    }

    fn select(&mut self, title: &str) {
        let key = self.row(title).key.clone();
        self.with(|view, _, _| view.select(&key));
    }

    fn row(&self, title: &str) -> &Row {
        self.rows
            .iter()
            .find(|row| row.title == title)
            .unwrap_or_else(|| panic!("a row {title}"))
    }

    /// Each row as `kind start title`.
    fn list(&self) -> Vec<String> {
        self.rows
            .iter()
            .map(|row| {
                let words = [row.kind, &row.start, &row.title];
                words
                    .into_iter()
                    .filter(|word| !word.is_empty())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect()
    }

    fn current(&self) -> Option<&str> {
        let mut current = self.rows.iter().filter(|row| row.current);
        let first = current.next();
        assert!(current.next().is_none(), "one row at most is chosen");
        first.map(|row| row.title.as_str())
    }

    fn did(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.did)
    }

    fn face(&self) -> Face {
        self.view.face(&self.calendar)
    }
}

fn replay(rows: &mut Vec<Row>, steps: Vec<Step<Row>>) {
    for step in steps {
        match step {
            Step::Remove { first, count } => {
                assert!(count > 0 && first + count <= rows.len());
                rows.drain(first..first + count);
            }
            Step::Insert { first, rows: new } => {
                assert!(!new.is_empty() && first <= rows.len());
                rows.splice(first..first, new);
            }
            Step::Change { at, row } => {
                assert_ne!(rows[at], row, "only what is another one is told");
                rows[at] = row;
            }
        }
    }
}

fn week() -> ShownView {
    let mut past = meeting("Design review", -HOUR);
    past.phase = EventPhase::Past;
    past.place.room = "Room 4".to_owned();
    let mut soon = meeting("Stand-up", 10 * MINUTE);
    soon.place.online = Some(MeetingService::Teams);
    soon.joins = true;
    let mut call = meeting("Supplier call", 2 * HOUR);
    call.is_online = true;
    call.meaning = Meaning::NotAnswered;
    // "Stand-up".
    call.overlaps = Some(Overlapped { first: 6, more: 0 });
    agenda(
        17,
        vec![
            whole("Release week", 17, 19),
            whole("Mara on holiday", 18, 19),
            whole("Fair", 18, 19),
            whole("Office party", 18, 19),
            whole("Audit", 18, 19),
            past,
            soon,
            call,
            meeting("Budget check", DAY),
            meeting("Year-end numbers", 7 * DAY),
        ],
    )
}

/// The week without the event of this title, whose place nobody names.
fn week_without(title: &str) -> ShownView {
    let rows = week().rows;
    let left = rows.into_iter().filter(|row| row.title != title);
    let left = left.map(|row| EventRow {
        overlaps: None,
        ..row
    });
    agenda(17, left.collect())
}

#[test]
fn the_days_from_top_to_bottom() {
    let run = Run::new(week());
    assert_eq!(
        run.list(),
        [
            "day Today",
            "all-day All day Release week",
            "event 09:00 Design review",
            "now 10:00",
            "event 10:10 Stand-up",
            "event 12:00 Supplier call",
            "day Tomorrow",
            "all-day All day Release week",
            "all-day Mara on holiday",
            "all-day Fair",
            "more 2 more",
            "event 10:00 Budget check",
            "day Thursday 24 December",
            "event 10:00 Year-end numbers",
        ]
    );
    assert_eq!(run.face().state, "rows");
    assert_eq!(run.face().date_text, "Thursday 17 December");
    let ends: Vec<usize> = (0..run.rows.len())
        .filter(|at| run.rows[*at].group_end)
        .collect();
    assert_eq!(ends, [1, 10]);
    assert!(run.row("Design review").past && !run.row("Stand-up").past);
    assert!(run.row("Stand-up").joinable && !run.row("Supplier call").joinable);
    assert!(run.row("Stand-up").online && !run.row("Design review").online);
    // Online also where nobody knows with which service.
    assert!(run.row("Supplier call").online);
    assert_eq!(run.row("Supplier call").place, "Online · not answered yet");
    assert_eq!(run.row("Supplier call").overlap, "Overlaps with Stand-up");
    assert_eq!(run.row("Supplier call").end, "12:30");
    for title in ["Release week", "Stand-up"] {
        assert_eq!(
            (run.row(title).shape, run.row(title).colour),
            ("square", "blue")
        );
    }
    assert_eq!((run.rows[0].shape, run.rows[0].colour), ("", ""));
}

/// Before the present day and after the next seven every day has its date, and none has the line of the present.
#[test]
fn other_days_than_the_coming_ones() {
    let mut run = Run::new(week());
    run.select("Stand-up");
    run.did();
    run.told(agenda(24, vec![meeting("Year-end numbers", 7 * DAY)]));
    assert_eq!(
        run.list(),
        ["day Thursday 24 December", "event 10:00 Year-end numbers"]
    );
    // From their top, and the event that was chosen is none of them.
    assert_eq!(run.did(), [Effect::LookAway, Effect::Reveal(0)]);
    assert_eq!(run.face().date_text, "Thursday 24 December");
    run.told(agenda(10, vec![meeting("Offsite", -6 * DAY)]));
    assert_eq!(
        run.list(),
        [
            "day Friday 11 December",
            "event 10:00 Offsite",
            "day Today",
            "nothing Nothing today",
        ]
    );
    // One that is on both pages stays chosen.
    run.told(week());
    run.select("Year-end numbers");
    run.did();
    run.told(agenda(24, vec![meeting("Year-end numbers", 7 * DAY)]));
    assert_eq!(run.current(), Some("Year-end numbers"));
    assert_eq!(run.did(), [Effect::Reveal(0)]);
}

#[test]
fn days_without_anything_say_so_only_when_it_is_known() {
    let mut run = Run::new(agenda(24, Vec::new()));
    assert_eq!(run.list(), ["nothing Nothing in these days"]);
    let some_missing = |first| ShownView {
        not_here: vec![asya_mail_core::CalendarId::from_raw(1).expect("a calendar")],
        ..agenda(first, Vec::new())
    };
    run.told(some_missing(24));
    assert_eq!(
        run.list(),
        ["nothing Not all of these days are on this computer yet"]
    );
    run.hears(&holds(0, None, Some((DAY, 1))));
    run.told(some_missing(17));
    assert_eq!(
        run.list(),
        [
            "day Today",
            "nothing Not all of today is on this computer yet"
        ]
    );
    assert_eq!(run.rows[1].place, "");
}

/// The state first, then what the calendar's other views say too.
#[test]
fn what_a_screen_reader_says() {
    let run = Run::new(week());
    for (title, words) in [
        ("Today", "Today"),
        (
            "Design review",
            "Over. Design review. Thursday 17 December, 09:00 to 09:30. Room 4.",
        ),
        (
            "Supplier call",
            "Not answered. Supplier call. Thursday 17 December, 12:00 to 12:30. Online. Overlaps with Stand-up.",
        ),
        (
            "Mara on holiday",
            "Mara on holiday. Friday 18 December, all day.",
        ),
        ("2 more", "2 more, all day"),
    ] {
        assert_eq!(run.row(title).spoken_name, words);
    }
    let now = run.rows.iter().find(|row| row.kind == "now").expect("now");
    assert_eq!(now.spoken_name, "Now, 10:00");
}

#[test]
fn what_was_cancelled_and_what_waits() {
    let mut off = meeting("Offsite", HOUR);
    off.meaning = Meaning::Cancelled;
    let mut waits = whole("Fair", 17, 18);
    waits.saving = Saving::Waiting;
    let mut secret = meeting("", 2 * HOUR);
    secret.is_private = true;
    let run = Run::new(agenda(17, vec![waits, off, secret]));
    assert!(run.row("Offsite").struck && !run.row("Fair").struck);
    let said = |title: &str| run.row(title).spoken_name.clone();
    assert!(said("Offsite").starts_with("Cancelled. Offsite."));
    assert!(said("Fair").starts_with("Waiting to be saved. Fair."));
    assert!(said("Private event").starts_with("Private. Private event."));
}

#[test]
fn a_meeting_over_several_days_says_until() {
    let mut long = event("Offsite", OccurrenceTime::Timed(at(-DAY), at(2 * HOUR)));
    long.phase = EventPhase::Now;
    let run = Run::new(agenda(17, vec![long]));
    let row = run.row("Offsite");
    assert_eq!((row.start.as_str(), row.end.as_str()), ("until", "12:00"));
    assert_eq!(run.list().last().map(String::as_str), Some("now 10:00"));
}

#[test]
fn a_day_without_a_meeting() {
    let mut run = Run::new(agenda(17, Vec::new()));
    assert_eq!(run.list(), ["day Today", "nothing Nothing today"]);
    assert_eq!(
        (run.rows[1].place.as_str(), run.rows[1].spoken_name.as_str()),
        ("", "Nothing today")
    );
    run.hears(&holds(0, None, Some((DAY, 1))));
    assert_eq!(run.rows[1].place, "The next meeting is tomorrow at 10:00.");
    assert_eq!(
        run.rows[1].spoken_name,
        "Nothing today. The next meeting is tomorrow at 10:00."
    );
    // Something that lasts all day is not nothing, and has no time to draw a line at.
    let run = Run::new(agenda(17, vec![whole("Fair", 17, 18)]));
    assert_eq!(run.list(), ["day Today", "all-day All day Fair"]);
}

#[test]
fn the_agenda_opens_at_the_present_time() {
    let mut run = Run::hidden();
    run.told(week());
    assert_eq!(run.did(), [], "nobody sees it");
    run.show();
    assert_eq!(run.did(), [Effect::Covers(true), Effect::Reveal(3)]);
    // A minute later the same row has another time, and nothing jumps.
    let mut later = week();
    later.now = Some(NowLine {
        day: 0,
        minute: 601,
        at: at(MINUTE),
    });
    run.told(later.clone());
    assert_eq!(run.rows[3].start, "10:01");
    assert_eq!(run.did(), []);
    // Another meeting began: the line goes below it.
    later.rows[6].phase = EventPhase::Now;
    if let ViewBody::Agenda(agenda) = &mut later.body {
        agenda.begun = 2;
    }
    run.told(later);
    assert_eq!(run.rows[4].kind, "now");
    let leave = |run: &mut Run| {
        run.with(|view, calendar, wall| {
            view.set_shown(false, calendar, wall);
            view.set_open(false);
        });
    };
    leave(&mut run);
    assert_eq!(run.did(), [Effect::Covers(false)]);
    leave(&mut run);
    assert_eq!(run.did(), [], "said once");
    run.show();
    assert_eq!(run.did(), [Effect::Covers(true), Effect::Reveal(4)]);
    // "Today", where it is today already.
    run.with(AgendaView::open_today);
    assert_eq!(run.did(), [Effect::Reveal(4)]);
}

#[test]
fn without_a_line_the_agenda_opens_at_its_top() {
    let mut run = Run::new(agenda(17, vec![whole("Fair", 17, 18)]));
    assert_eq!(run.did().last(), Some(&Effect::Reveal(0)));
}

/// Where the event stands in the list's place, one comes back to its row and not to the present time.
#[test]
fn back_from_the_event_one_is_where_one_was() {
    let mut run = Run::new(week());
    run.select("Year-end numbers");
    run.did();
    run.with(|view, calendar, wall| view.set_shown(false, calendar, wall));
    run.with(|view, calendar, wall| view.set_shown(true, calendar, wall));
    let row = run.rows.iter().position(|row| row.current).expect("chosen");
    assert_eq!(run.did(), [Effect::Reveal(row)]);
}

#[test]
fn choosing_shows_the_details() {
    let mut run = Run::new(week());
    run.did();
    run.select("Stand-up");
    assert_eq!(run.current(), Some("Stand-up"));
    assert_eq!(run.did(), [Effect::Look(id("Stand-up"))]);
    run.select("Stand-up");
    assert_eq!(run.did(), [], "it is chosen");
    // What cannot be chosen.
    run.select("Today");
    assert_eq!(run.current(), Some("Stand-up"));
    // The same event on two days is chosen on one.
    run.select("Release week");
    assert_eq!(run.current(), Some("Release week"));
    // "2 more" is no event.
    run.select("2 more");
    assert_eq!(
        run.did(),
        [Effect::Look(id("Release week")), Effect::LookAway]
    );
}

/// The details beside the list serve every view, and what was found by a search.
#[test]
fn the_details_are_shared() {
    let mut run = Run::new(week());
    let week_view = || shown(View::Week, &[day(17)], Vec::new(), Room::Lines(5));
    run.told(week_view());
    run.did();
    assert_eq!(run.did(), [], "nothing was chosen");
    run.told(week());
    run.select("Stand-up");
    run.did();
    // A search over the agenda was closed.
    run.with(|view, _, _| view.look_again());
    assert_eq!(run.did(), [Effect::Look(id("Stand-up"))]);
    // It is open: its results have the details.
    run.with(|view, calendar, wall| view.set_shown(false, calendar, wall));
    run.with(|view, _, _| view.look_again());
    assert_eq!(run.did(), []);
    // Another view came: it begins with none.
    run.told(week_view());
    assert_eq!(run.did(), [Effect::LookAway]);
    assert_eq!(run.current(), None);
    // The list stays as it was for the way back, with nothing chosen in it.
    run.told(week_view());
    assert_eq!(run.did(), []);
    assert_ne!(run.rows, []);
    run.with(|view, calendar, wall| view.set_shown(true, calendar, wall));
    run.with(|view, _, _| view.look_again());
    assert_eq!(run.did(), [Effect::Reveal(3)]);
}

/// What was written and not sent has no details: a press opens its form.
#[test]
fn a_draft_opens_its_form() {
    let draft = row(5, "Lunch with Sam", timed(HOUR));
    let mut run = Run::new(agenda(17, vec![meeting("Stand-up", 0), draft]));
    run.select("Stand-up");
    run.did();
    assert!(run.row("Lunch with Sam").key.opens() && !run.row("Stand-up").key.opens());
    run.select("Lunch with Sam");
    assert_eq!(run.did(), [Effect::LookAway], "the keys only stand on it");
    let key = run.row("Lunch with Sam").key.clone();
    run.with(|view, _, _| view.open_row(&key));
    assert_eq!(run.current(), Some("Lunch with Sam"));
    assert_eq!(run.did(), [Effect::Resume(5)]);
}

#[test]
fn the_rest_of_a_day_unfolds() {
    let mut run = Run::new(week());
    run.did();
    let more = run.row("2 more").key.clone();
    assert!(more.opens());
    // With the mouse: nothing is chosen.
    let mut mouse = Run::new(week());
    mouse.did();
    mouse.with(|view, _, _| view.open_row(&more));
    assert_eq!(mouse.current(), None);
    assert_eq!(mouse.did(), []);
    // With the keys on it: they go to the first of the rest.
    run.select("2 more");
    run.with(|view, _, _| view.open_row(&more));
    assert_eq!(run.current(), Some("Office party"));
    assert_eq!(run.did().last(), Some(&Effect::Look(id("Office party"))));
    assert!(run.row("Audit").group_end && !run.row("Fair").group_end);
    // It stays so when the calendar is read again.
    run.told(week());
    assert_eq!(run.current(), Some("Office party"));
    // Anything else unfolds nothing.
    let before = run.rows.clone();
    let today = run.rows[0].key.clone();
    run.with(|view, _, _| view.open_row(&today));
    assert_eq!(run.rows, before);
    // A day that is over is forgotten.
    run.told(agenda(17, Vec::new()));
    assert!(run.view.unfolded.is_empty());
}

#[test]
fn the_choice_stays_with_its_event() {
    let mut run = Run::new(week());
    run.select("Supplier call");
    run.did();
    // It was moved to tomorrow.
    let mut rows = week_without("Supplier call").rows;
    rows.push(meeting("Supplier call", DAY + 2 * HOUR));
    run.told(agenda(17, rows));
    assert_eq!(run.current(), Some("Supplier call"));
    assert_eq!(run.did(), []);
    // It is gone: nothing is chosen, and the details say so themselves.
    run.told(week_without("Supplier call"));
    assert_eq!(run.current(), None);
    assert_eq!(run.did(), []);
}

/// The user came for it from outside, with the calendar still on its way.
#[test]
fn the_agenda_opens_at_a_meeting() {
    let mut run = Run::hidden();
    run.open_at("Budget check");
    assert_eq!(run.did(), []);
    run.show();
    assert_eq!(run.did(), [Effect::Covers(true)]);
    run.told(week());
    assert_eq!(run.current(), Some("Budget check"));
    let row = run.rows.iter().position(|row| row.current).expect("chosen");
    assert_eq!(
        run.did(),
        [Effect::Look(id("Budget check")), Effect::Reveal(row)]
    );
    run.told(week());
    assert_eq!(run.did(), [], "not on to the present time");
    // One behind "2 more", which is there already.
    run.open_at("Audit");
    assert_eq!(run.current(), Some("Audit"));
    // The same again: it is brought back on screen.
    run.did();
    run.open_at("Audit");
    assert!(matches!(
        run.did()[..],
        [Effect::Look(_), Effect::Reveal(_)]
    ));
    // One that was cancelled a moment ago: its details say so, the list shows the present time.
    run.open_at("cancelled");
    assert_eq!(run.did(), [], "it may be in the view that comes");
    run.told(week());
    assert_eq!(run.current(), None);
    assert_eq!(
        run.did(),
        [Effect::Look(id("cancelled")), Effect::Reveal(3)]
    );
}

#[test]
fn join_is_only_where_the_core_has_it() {
    let mut run = Run::new(week());
    run.did();
    for title in ["Stand-up", "Supplier call", "Today", "Release week"] {
        let row = run.row(title).clone();
        run.with(|view, _, _| view.join(&row, ParentWindow::none()));
    }
    let join = CalendarCommand::Join {
        key: id("Stand-up"),
        window: ParentWindow::none(),
    };
    assert_eq!(run.did(), [Effect::Send(join)]);
}

#[test]
fn a_link_that_did_not_open_can_be_copied() {
    let mut run = Run::new(week());
    run.did();
    run.hears(&Event::Calendar(CalendarEvent::LinkFailed {
        key: id("Stand-up"),
        link: Some(LinkText("https://teams.example.com/join".to_owned())),
    }));
    let notice = Notice {
        text: "Couldn't open your browser.".to_owned(),
        offer: Some((
            "Copy the link",
            Offer::Copy("https://teams.example.com/join".to_owned()),
        )),
        error: true,
        undoable: false,
    };
    assert_eq!(run.did(), [Effect::Tell(notice)]);
}

#[test]
fn a_meeting_without_a_link_says_where_to_look() {
    let mut run = Run::new(week());
    run.did();
    run.hears(&Event::Calendar(CalendarEvent::LinkFailed {
        key: EventKey::Draft(1),
        link: None,
    }));
    let notice = Notice {
        text: "This meeting has no link that Asya Mail knows. Open the event to see its text."
            .to_owned(),
        offer: None,
        error: true,
        undoable: false,
    };
    assert_eq!(run.did(), [Effect::Tell(notice)]);
}

fn page(known: Known, troubles: &[(AccountId, Trouble)]) -> ShownView {
    ShownView {
        known,
        troubles: troubles
            .iter()
            .map(|&(account, trouble)| AccountTrouble { account, trouble })
            .collect(),
        body: ViewBody::Agenda(AgendaDays::default()),
        ..agenda(17, Vec::new())
    }
}

#[test]
fn a_page_says_why_there_are_no_days() {
    let mut run = Run::hidden();
    let first = run.face();
    assert_eq!(
        (first.state, first.page_note.as_str()),
        ("loading", "Loading your agenda…")
    );
    assert_eq!(first.date_text, "Thursday 17 December");
    let summary = account(AccountKind::WorkOrSchool, "alex@example.com");
    run.hears(&Event::Accounts(vec![summary.clone()]));
    let mut shown = |known, troubles: &[(AccountId, Trouble)]| {
        run.told(page(known, troubles));
        let face = run.face();
        assert_eq!(run.rows.len(), 0);
        (
            face.state,
            face.page_title,
            face.page_note,
            face.page_action,
        )
    };
    let words = |state: &'static str, title: &str, note: &str, action: &'static str| {
        (state, title.to_owned(), note.to_owned(), action)
    };
    assert_eq!(
        shown(Known::Loading, &[]),
        words("loading", "", "Loading your agenda…", "")
    );
    assert_eq!(
        shown(Known::Unavailable { offline: true }, &[]),
        words(
            "offline",
            "Your agenda isn't on this computer yet",
            "It loads when you're back online.",
            "Try again"
        )
    );
    let failed = Known::Unavailable { offline: false };
    let title = "Couldn't load your agenda";
    for (whose, troubles) in [
        ("The server", &[][..]),
        ("Microsoft", &[(summary.id, Trouble::NoAnswer)]),
        // Nobody knows whose the other one is.
        (
            "The server",
            &[
                (summary.id, Trouble::SignInAgain),
                (work(), Trouble::NoAnswer),
            ],
        ),
    ] {
        let keeps = format!("{whose} didn't answer. Asya Mail keeps trying.");
        assert_eq!(
            shown(failed, troubles),
            words("failed", title, &keeps, "Try again")
        );
    }
    let again = [
        (work(), Trouble::NoCalendar),
        (summary.id, Trouble::SignInAgain),
    ];
    assert_eq!(
        shown(failed, &again),
        words("failed", title, "Work needs you to sign in again.", "")
    );
    assert_eq!(
        shown(failed, &[(summary.id, Trouble::KeyringLocked)]),
        words("failed", title, "Your keyring is locked.", "Try again")
    );
    assert_eq!(
        shown(Known::NoCalendar, &[]),
        words(
            "none",
            "No calendar",
            "None of your accounts has one that Asya Mail can read.",
            ""
        )
    );
}

#[test]
fn a_page_is_said_once_and_only_while_it_is_seen() {
    let mut run = Run::hidden();
    let none = || page(Known::NoCalendar, &[]);
    run.told(none());
    assert_eq!(run.did(), []);
    run.show();
    run.told(none());
    let said: Vec<Effect> = run
        .did()
        .into_iter()
        .filter(|effect| matches!(effect, Effect::Announce(_)))
        .collect();
    let words = "No calendar. None of your accounts has one that Asya Mail can read.";
    assert_eq!(said, [Effect::Announce(words.to_owned())]);
    // The days come at last: they open at the present time.
    run.told(week());
    assert_eq!(run.did(), [Effect::Reveal(3)]);
    run.with(|view, _, _| view.try_again());
    assert_eq!(run.did(), [Effect::Send(CalendarCommand::Refresh)]);
}

/// Nothing of an account that was removed stays on the way back to the agenda.
#[test]
fn an_account_takes_its_events_with_it() {
    let mut run = Run::new(week());
    run.select("Stand-up");
    run.did();
    let mut other = account(AccountKind::WorkOrSchool, "alex@example.com");
    other.id = work();
    run.hears(&Event::Accounts(vec![other]));
    assert_ne!(run.rows, []);
    assert_eq!(run.did(), []);
    run.hears(&Event::Accounts(Vec::new()));
    assert_eq!(run.rows, []);
    assert_eq!(run.face().state, "loading");
    assert_eq!(run.did(), [Effect::LookAway]);
}

/// The status bar speaks of today in every view of the calendar, by what the core counted.
#[test]
fn the_status_bar_says_what_today_holds() {
    let mut run = Run::hidden();
    let text = |run: &Run| run.view.status_text(&run.calendar);
    run.hears(&holds(3, None, None));
    assert_eq!(text(&run), None, "the folder's counts");
    run.with(|view, _, _| view.set_open(true));
    assert_eq!(run.did(), [Effect::Covers(true)]);
    for (holds, words) in [
        (holds(3, None, None), "Today · 3 meetings"),
        (
            holds(3, None, Some((2 * HOUR, 0))),
            "Today · 3 meetings, next at 12:00",
        ),
        (
            holds(3, Some(10), Some((10 * MINUTE, 0))),
            "Today · 3 meetings, next in 10 min",
        ),
        // The next one is tomorrow.
        (holds(1, None, Some((DAY, 1))), "Today · 1 meeting"),
        (holds(0, None, Some((DAY, 1))), "Today · no meetings"),
        // Not the folder's.
        (Event::Calendar(CalendarEvent::Today(None)), ""),
    ] {
        run.hears(&holds);
        assert_eq!(text(&run).as_deref(), Some(words));
    }
}

#[test]
fn events_of_others_change_nothing() {
    let mut view = AgendaView::default();
    let calendar = calendar(NOW);
    let changes = Event::Calendar(CalendarEvent::Changes(Vec::new()));
    assert!(!view.apply(&changes, &calendar, &wall()));
    assert_eq!(view.take_effects(), []);
}

#[test]
fn the_keys_skip_what_cannot_be_chosen() {
    let run = Run::new(week());
    let walk = |mut at: i32, step: i32| {
        let mut titles = Vec::new();
        while let Some(row) = next(&run.rows, at, step) {
            titles.push(run.rows[row].title.clone());
            at = i32::try_from(row).expect("a row");
        }
        titles
    };
    let down = walk(-1, 1);
    assert_eq!(
        down[..4],
        ["Release week", "Design review", "Stand-up", "Supplier call"]
    );
    assert!(down.contains(&"2 more".to_owned()));
    let mut up = walk(i32::try_from(run.rows.len()).expect("few"), -1);
    up.reverse();
    assert_eq!(down, up);
    for (row, step) in [(0, 0), (i32::MAX, 1), (i32::MIN, -1), (100, 1)] {
        assert_eq!(next(&run.rows, row, step), None);
    }
    assert_eq!(next(&[], -1, 1), None);
}

#[test]
fn the_clock_s_conventions() {
    let mut run = Run::new(week());
    run.calendar = american(NOW);
    run.with(|_, _, _| {});
    assert_eq!(run.row("Stand-up").start, "10:10 AM");
    assert_eq!(run.face().widest_time, "10:00 AM");
    assert_eq!(run.face().date_text, "Thursday, December 17");
}

fn some_days() -> impl Strategy<Value = ShownView> {
    let names = || proptest::collection::hash_set((0_u8..12, 0_u8..8), 0..9);
    (names(), names(), 10_u8..25, 0_usize..7).prop_map(|(whole_days, timed, first, begun)| {
        let whole_days = whole_days.into_iter().map(|(name, after)| {
            whole(
                &format!("whole {name}"),
                first + after % 6,
                first + after % 6 + 1,
            )
        });
        let timed = timed.into_iter().map(|(name, after)| {
            let days = i64::from(first) - 17 + i64::from(after);
            meeting(
                &format!("meeting {name}"),
                days * DAY + i64::from(name) * HOUR,
            )
        });
        let mut names = HashSet::new();
        let rows = whole_days.chain(timed);
        let mut view = agenda(
            first,
            rows.filter(|row| names.insert(row.title.clone())).collect(),
        );
        if let ViewBody::Agenda(agenda) = &mut view.body {
            agenda.begun = begun;
        }
        view
    })
}

proptest! {
    /// Whatever the core says after whatever, the model gets there in ranges that are in it.
    #[test]
    fn every_change_can_be_replayed(views in proptest::collection::vec(some_days(), 1..6), pick in 0_usize..20) {
        let mut run = Run::hidden();
        run.show();
        for view in views {
            run.told(view);
            let key = run.rows[pick % run.rows.len()].key.clone();
            run.with(|view, _, _| view.select(&key));
            run.with(|view, _, _| view.open_row(&key));
            prop_assert!(run.rows.iter().filter(|row| row.current).count() <= 1);
            prop_assert!(run.rows.iter().filter(|row| row.kind == "now").count() <= 1);
        }
    }

    /// What stays is not taken out and put back.
    #[test]
    fn the_same_again_changes_nothing(view in some_days()) {
        let mut run = Run::new(view.clone());
        run.told(view);
        prop_assert_eq!(plan(&run.rows, &run.view.rows(&run.calendar, &wall()), |row| row.key.clone()), Vec::new());
    }
}
