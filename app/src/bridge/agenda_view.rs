//! What the `Agenda` model shows: the eight days of the calendar's fifth view as one list, which row is chosen, and what its
//! invokables ask of the core (ARCHITECTURE §9.10, §9.14). Plain Rust, tested without Qt.
//!
//! It compares no time with now: what is over, what can be joined and where the present time goes are the core's. A row is known by
//! its day and its event, so the chosen one stays where it is while others come and go.

use std::collections::HashSet;

use asya_mail_core::calendar::{
    CalendarCommand, CalendarEvent, Key as EventKey, ListedDay, Meaning, Row as EventRow,
    ShownView, Today, View, ViewBody, Wall,
};
use asya_mail_core::{Day, Event, EventPhase, Known, OccurrenceTime, ParentWindow, Trouble};

use super::agenda_text as words;
use super::calendar_text::{self, Names, Words};
use super::mail_data::MailData;
use super::reading_view::{Notice, Offer};
use super::when::Calendar;

/// How many events that last all day a day shows; the rest wait behind "2 more".
const ALL_DAY_SHOWN: usize = 3;

/// What a row stands for.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Key {
    Day(Day),
    AllDay(Day, EventKey),
    More(Day),
    Timed(Day, EventKey),
    Now,
    Nothing,
}

impl Key {
    /// The event of the row.
    fn event(&self) -> Option<&EventKey> {
        match self {
            Self::AllDay(_, event) | Self::Timed(_, event) => Some(event),
            Self::Day(_) | Self::More(_) | Self::Now | Self::Nothing => None,
        }
    }

    /// Whether the keys can stand on it.
    fn can_be_chosen(&self) -> bool {
        matches!(self, Self::AllDay(..) | Self::More(_) | Self::Timed(..))
    }

    /// What was written and not sent: it has its form, and no details.
    fn draft(&self) -> Option<i64> {
        match self.event() {
            Some(EventKey::Draft(draft)) => Some(*draft),
            _ => None,
        }
    }

    /// Whether a press opens it, in place of its details beside the list.
    pub(crate) fn opens(&self) -> bool {
        matches!(self, Self::More(_)) || self.draft().is_some()
    }

    fn kind(&self) -> &'static str {
        match self {
            Self::Day(_) => "day",
            Self::AllDay(..) => "all-day",
            Self::More(_) => "more",
            Self::Timed(..) => "event",
            Self::Now => "now",
            Self::Nothing => "nothing",
        }
    }
}

/// One row, as the model shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // one flag per role
pub(crate) struct Row {
    pub(crate) key: Key,
    pub(crate) kind: &'static str,
    pub(crate) title: String,
    pub(crate) start: String,
    pub(crate) end: String,
    pub(crate) place: String,
    pub(crate) online: bool,
    pub(crate) overlap: String,
    pub(crate) past: bool,
    pub(crate) joinable: bool,
    pub(crate) current: bool,
    pub(crate) group_end: bool,
    pub(crate) spoken_name: String,
    pub(crate) struck: bool,
    pub(crate) shape: &'static str,
    pub(crate) colour: &'static str,
}

impl Row {
    fn new(key: Key, title: String) -> Self {
        Self {
            kind: key.kind(),
            key,
            spoken_name: title.clone(),
            title,
            start: String::new(),
            end: String::new(),
            place: String::new(),
            online: false,
            overlap: String::new(),
            past: false,
            joinable: false,
            current: false,
            group_end: false,
            struck: false,
            shape: "",
            colour: "",
        }
    }

    /// What every row of an event has, whether it lasts all day or not. `rows` are all of the view.
    fn of(key: Key, event: &EventRow, rows: &[EventRow], words: &Words<'_>) -> Self {
        Self {
            spoken_name: words.spoken(event, rows),
            past: event.phase == EventPhase::Past,
            struck: event.meaning == Meaning::Cancelled,
            shape: calendar_text::shape(event.look.shape),
            colour: event.look.colour(),
            ..Self::new(key, words::title(&event.title, event.is_private))
        }
    }
}

/// The properties besides the rows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Face {
    pub(crate) state: &'static str,
    pub(crate) date_text: String,
    pub(crate) page_title: String,
    pub(crate) page_note: String,
    pub(crate) page_action: &'static str,
    pub(crate) widest_time: &'static str,
}

/// What the object does after a call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Effect {
    Send(CalendarCommand),
    /// The calendar covers the mail, or no longer does.
    Covers(bool),
    /// This event is looked at beside the list.
    Look(EventKey),
    /// None of them is any more.
    LookAway,
    /// What was written and not sent is written on.
    Resume(i64),
    /// Bring the row a third from the top.
    Reveal(usize),
    Announce(String),
    Tell(Notice),
}

/// What is to be brought on screen as soon as it is there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reveal {
    /// The present time.
    Now,
    /// The chosen meeting.
    Chosen,
}

/// The agenda.
#[derive(Debug, Default)]
pub(crate) struct AgendaView {
    /// The accounts and the calendars, for their names.
    data: MailData,
    names: Names,
    /// The view as it was told last. It stays while another one is on the screen, so that nothing flickers on the way back.
    agenda: Option<Box<ShownView>>,
    /// What today holds, for the status bar in every view.
    today: Option<Today>,
    /// The calendar stands in the place of mail, in whichever view.
    open: bool,
    /// The list is seen: its view is the agenda, and nothing covers it.
    shown: bool,
    chosen: Option<Key>,
    /// The event the user came for from outside of the calendar, until the view it is in is told.
    came_for: Option<EventKey>,
    /// The days whose events that last all day are all shown.
    unfolded: HashSet<Day>,
    reveal: Option<Reveal>,
    /// The page that was said aloud last.
    said: &'static str,
    effects: Vec<Effect>,
}

/// The days of a view that is an agenda.
fn days(view: &ShownView) -> &[ListedDay] {
    match &view.body {
        ViewBody::Agenda(agenda) => &agenda.days,
        _ => &[],
    }
}

fn first_day(view: &ShownView) -> Option<Day> {
    view.days.first().map(|day| day.day)
}

impl AgendaView {
    pub(crate) fn take_effects(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.effects)
    }

    /// Takes in an event; false when it says nothing of this.
    pub(crate) fn apply(&mut self, event: &Event, calendar: &Calendar, wall: &Wall) -> bool {
        match event {
            Event::Calendar(CalendarEvent::Shown(view)) => {
                if view.view != View::Agenda {
                    // The details serve the view that came, too.
                    return self.look_away();
                }
                self.shown_anew(view, calendar, wall);
            }
            Event::Calendar(CalendarEvent::Today(today)) => self.today = *today,
            Event::Calendar(CalendarEvent::Calendars(listed)) => self.names.set_calendars(listed),
            Event::Calendar(CalendarEvent::LinkFailed { link, .. }) => {
                let (text, offer) = match link {
                    Some(link) => (
                        "Couldn't open your browser.",
                        Some(("Copy the link", Offer::Copy(link.0.clone()))),
                    ),
                    None => (
                        "This meeting has no link that Asya Mail knows. Open the event to see its text.",
                        None,
                    ),
                };
                self.effects.push(Effect::Tell(Notice {
                    text: text.to_owned(),
                    offer,
                    error: true,
                    undoable: false,
                }));
            }
            Event::Calendar(_) => return false,
            event => {
                if !self.data.apply(event) {
                    return false;
                }
                let accounts = self.data.accounts().iter();
                self.names.accounts = accounts
                    .map(|account| (account.id, self.data.name(account.id).to_owned()))
                    .collect();
                // Nothing of an account that was removed stays, also while nobody looks and the core says nothing.
                let is_gone = |row: &EventRow| self.data.account(row.account).is_none();
                if matches!(event, Event::Accounts(_))
                    && let Some(view) = &self.agenda
                    && view.rows.iter().any(is_gone)
                {
                    self.agenda = None;
                    self.look_away();
                }
            }
        }
        self.settle(calendar, wall);
        true
    }

    fn shown_anew(&mut self, view: &ShownView, calendar: &Calendar, wall: &Wall) {
        let before = self.agenda.as_deref().and_then(first_day);
        let is_elsewhere = before != first_day(view);
        let all = days(view);
        self.unfolded
            .retain(|day| all.iter().any(|known| known.day == *day));
        self.agenda = Some(Box::new(view.clone()));
        if is_elsewhere {
            self.reveal.get_or_insert(Reveal::Now);
        }
        if let Some(event) = self.came_for.take() {
            let row = self.find(&event);
            self.arrive(row, event);
            return;
        }
        let Some(chosen) = &self.chosen else {
            return;
        };
        if self
            .rows(calendar, wall)
            .iter()
            .any(|row| row.key == *chosen)
        {
            return;
        }
        // It may be on another day now, or gone: then the details say what became of it. Other days have nothing to do with it.
        let elsewhere = chosen.event().cloned().and_then(|event| self.find(&event));
        if elsewhere.is_none() && is_elsewhere {
            self.look_away();
        }
        self.chosen = elsewhere;
    }

    /// Nothing is chosen any more; false when nothing was.
    fn look_away(&mut self) -> bool {
        let was_chosen = self.chosen.take().is_some();
        if was_chosen {
            self.effects.push(Effect::LookAway);
        }
        was_chosen
    }

    /// The first row of an event; it is unfolded when it is behind "2 more".
    fn find(&mut self, event: &EventKey) -> Option<Key> {
        let view = self.agenda.as_deref()?;
        let is_it = |place: &usize| view.rows.get(*place).is_some_and(|row| row.key == *event);
        for day in days(view) {
            if let Some(at) = day.all_day.iter().position(is_it) {
                if at >= ALL_DAY_SHOWN {
                    self.unfolded.insert(day.day);
                }
                return Some(Key::AllDay(day.day, event.clone()));
            }
            if day.timed.iter().any(is_it) {
                return Some(Key::Timed(day.day, event.clone()));
            }
        }
        None
    }

    /// Brings on screen what waited for it, and says aloud that there is a page instead.
    fn settle(&mut self, calendar: &Calendar, wall: &Wall) {
        if !self.shown {
            return;
        }
        let face = self.face(calendar);
        if face.state != self.said {
            self.said = face.state;
            if matches!(face.state, "offline" | "failed" | "none") {
                let text = format!("{}. {}", face.page_title, face.page_note);
                self.effects.push(Effect::Announce(text));
            }
        }
        let Some(reveal) = self.reveal.filter(|_| face.state == "rows") else {
            return;
        };
        let rows = self.rows(calendar, wall);
        let row = match reveal {
            Reveal::Chosen => rows.iter().position(|row| row.current),
            // Without one, these days or today have no times: from the top.
            Reveal::Now => rows.iter().position(|row| row.key == Key::Now),
        };
        self.reveal = None;
        self.effects.push(Effect::Reveal(row.unwrap_or(0)));
    }

    // ----- What the object shows -----

    pub(crate) fn face(&self, calendar: &Calendar) -> Face {
        let first = self.agenda.as_deref().and_then(first_day);
        let first = first.or_else(|| calendar.today());
        let mut face = Face {
            state: "loading",
            date_text: first.map(|day| calendar.date(day)).unwrap_or_default(),
            page_note: "Loading your agenda…".to_owned(),
            widest_time: calendar.widest_time(),
            ..Face::default()
        };
        let Some(agenda) = &self.agenda else {
            return face;
        };
        match agenda.known {
            Known::Loading => {}
            Known::Current | Known::AsOf { .. } => {
                face.state = "rows";
                face.page_note = String::new();
            }
            Known::Unavailable { offline: true } => {
                face.state = "offline";
                "Your agenda isn't on this computer yet".clone_into(&mut face.page_title);
                "It loads when you're back online.".clone_into(&mut face.page_note);
                face.page_action = "Try again";
            }
            Known::Unavailable { offline: false } => {
                face.state = "failed";
                "Couldn't load your agenda".clone_into(&mut face.page_title);
                (face.page_note, face.page_action) = self.why(agenda);
            }
            Known::NoCalendar => {
                face.state = "none";
                "No calendar".clone_into(&mut face.page_title);
                "None of your accounts has one that Asya Mail can read."
                    .clone_into(&mut face.page_note);
            }
        }
        face
    }

    /// Why nothing could be read, and what helps. What the user can do comes first.
    fn why(&self, agenda: &ShownView) -> (String, &'static str) {
        let of = |trouble| {
            agenda
                .troubles
                .iter()
                .find(move |account| account.trouble == trouble)
        };
        if of(Trouble::KeyringLocked).is_some() {
            return ("Your keyring is locked.".to_owned(), "Try again");
        }
        if of(Trouble::NoAnswer).is_none()
            && let Some(account) = of(Trouble::SignInAgain)
        {
            // Trying again changes nothing; the bar at the bottom signs in.
            return (format!("{}.", self.data.needs_words(account.account)), "");
        }
        // Several of them can be silent.
        let silent = agenda.troubles.iter();
        let silent = silent.filter(|one| one.trouble == Trouble::NoAnswer);
        let silent: Vec<_> = silent.map(|one| one.account).collect();
        let whose = self.data.company(&silent);
        (
            format!("{whose} didn't answer. Asya Mail keeps trying."),
            "Try again",
        )
    }

    /// What the status bar says while the calendar is open: "Today · 5 meetings, next in 12 min".
    pub(crate) fn status_text(&self, calendar: &Calendar) -> Option<String> {
        if !self.open {
            return None;
        }
        let Some(today) = &self.today else {
            return Some(String::new());
        };
        let count = match today.meetings {
            0 => return Some("Today · no meetings".to_owned()),
            1 => "1 meeting".to_owned(),
            count => format!("{count} meetings"),
        };
        let next = match (today.starts_in, today.next) {
            (Some(minutes), _) => format!(", next in {minutes} min"),
            (None, Some(next)) if next.ahead == 0 => {
                format!(", next at {}", calendar.time_of_day(next.at))
            }
            _ => String::new(),
        };
        Some(format!("Today · {count}{next}"))
    }

    /// The rows in order.
    pub(crate) fn rows(&self, calendar: &Calendar, wall: &Wall) -> Vec<Row> {
        let mut rows = Vec::new();
        let Some(view) = self.agenda.as_deref() else {
            return rows;
        };
        let ViewBody::Agenda(agenda) = &view.body else {
            return rows;
        };
        let words = Words {
            calendar,
            wall,
            names: &self.names,
        };
        let today = view.days.iter().find(|day| day.is_today);
        let today = today.map(|day| day.day).or_else(|| calendar.today());
        for day in &agenda.days {
            let ahead = today.map(|today| day.day.epoch_days() - today.epoch_days());
            // Another day than the coming ones has its date.
            let ahead = ahead.and_then(|ahead| u8::try_from(ahead).ok());
            let heading = words::heading(day.day, ahead.unwrap_or(u8::MAX), calendar);
            rows.push(Row::new(Key::Day(day.day), heading));
            self.all_day(view, day, &words, &mut rows);
            let is_today = ahead == Some(0);
            for (at, place) in day.timed.iter().enumerate() {
                if is_today && at == agenda.begun {
                    now_line(view, &words, &mut rows);
                }
                let row = view.rows.get(*place);
                rows.extend(row.map(|row| timed(day.day, row, &view.rows, &words)));
            }
            if !is_today {
                continue;
            }
            if day.timed.is_empty() && day.all_day.is_empty() {
                rows.push(self.nothing_today(view, calendar));
            } else if !day.timed.is_empty() && agenda.begun >= day.timed.len() {
                now_line(view, &words, &mut rows);
            }
        }
        if rows.is_empty() && matches!(view.known, Known::Current | Known::AsOf { .. }) {
            let title = if view.not_here.is_empty() {
                "Nothing in these days"
            } else {
                "Not all of these days are on this computer yet"
            };
            rows.push(Row::new(Key::Nothing, title.to_owned()));
        }
        if let Some(chosen) = &self.chosen
            && let Some(row) = rows.iter_mut().find(|row| row.key == *chosen)
        {
            row.current = true;
        }
        rows
    }

    /// Today without anything, and when the next meeting is. What isn't here yet may have something.
    fn nothing_today(&self, view: &ShownView, calendar: &Calendar) -> Row {
        if !view.not_here.is_empty() {
            let title = "Not all of today is on this computer yet";
            return Row::new(Key::Nothing, title.to_owned());
        }
        let mut nothing = Row::new(Key::Nothing, "Nothing today".to_owned());
        if let Some(next) = self.today.and_then(|today| today.next) {
            nothing.place = words::upcoming(next.at, next.ahead, calendar);
            nothing.spoken_name = format!("Nothing today. {}", nothing.place);
        }
        nothing
    }

    fn all_day(&self, view: &ShownView, day: &ListedDay, words: &Words<'_>, rows: &mut Vec<Row>) {
        let first = rows.len();
        let shown = if self.unfolded.contains(&day.day) {
            day.all_day.len()
        } else {
            day.all_day.len().min(ALL_DAY_SHOWN)
        };
        let events = day.all_day[..shown]
            .iter()
            .filter_map(|place| view.rows.get(*place));
        rows.extend(events.map(|event| {
            let key = Key::AllDay(day.day, event.key.clone());
            Row::of(key, event, &view.rows, words)
        }));
        let more = day.all_day.len() - shown;
        if more > 0 {
            rows.push(Row {
                spoken_name: format!("{more} more, all day"),
                ..Row::new(Key::More(day.day), format!("{more} more"))
            });
        }
        if let Some(row) = rows.get_mut(first) {
            "All day".clone_into(&mut row.start);
        }
        if rows.len() > first
            && let Some(row) = rows.last_mut()
        {
            row.group_end = true;
        }
    }

    // ----- What the user does -----

    /// The calendar came to stand in the place of mail, or left it: the notifications have to know that no mail is seen.
    pub(crate) fn set_open(&mut self, open: bool) {
        if self.open == open {
            return;
        }
        self.open = open;
        self.effects.push(Effect::Covers(open));
    }

    /// Somebody sees the list, or no longer does.
    pub(crate) fn set_shown(&mut self, shown: bool, calendar: &Calendar, wall: &Wall) {
        if self.shown == shown {
            return;
        }
        self.shown = shown;
        if shown {
            self.said = "";
            // Back from the details, where they stood in the list's place, one is where one was.
            let reveal = match self.chosen {
                Some(_) => Reveal::Chosen,
                None => Reveal::Now,
            };
            self.reveal.get_or_insert(reveal);
            self.settle(calendar, wall);
        } else {
            self.reveal = None;
        }
    }

    pub(crate) fn select(&mut self, row: &Key) {
        if !row.can_be_chosen() || self.chosen.as_ref() == Some(row) {
            return;
        }
        self.chosen = Some(row.clone());
        self.look();
    }

    /// The details show what is chosen.
    fn look(&mut self) {
        let event = self.chosen.as_ref().filter(|row| row.draft().is_none());
        self.effects.push(match event.and_then(Key::event) {
            Some(event) => Effect::Look(event.clone()),
            None => Effect::LookAway,
        });
    }

    /// The details showed something else meanwhile: a result of a search that is closed now.
    pub(crate) fn look_again(&mut self) {
        if self.shown && self.chosen.is_some() {
            self.look();
        }
    }

    /// Opens a row that has no details: what was written and not sent, in its form, or "2 more".
    pub(crate) fn open_row(&mut self, row: &Key) {
        match row.draft() {
            Some(draft) => {
                self.select(row);
                self.effects.push(Effect::Resume(draft));
            }
            None => self.show_more(row),
        }
    }

    /// Shows the rest of a day's events that last all day. Where the keys stood on "2 more", they
    /// stand on the first of them.
    fn show_more(&mut self, row: &Key) {
        let Key::More(day) = row else {
            return;
        };
        self.unfolded.insert(*day);
        if self.chosen.as_ref() == Some(row) {
            self.chosen = None;
            let first = self.agenda.as_deref().and_then(|view| {
                let day = days(view).iter().find(|known| known.day == *day)?;
                let event = view.rows.get(*day.all_day.get(ALL_DAY_SHOWN)?)?;
                Some(Key::AllDay(day.day, event.key.clone()))
            });
            if let Some(first) = first {
                self.select(&first);
            }
        }
    }

    /// Joins the meeting of a row that has "Join".
    pub(crate) fn join(&mut self, row: &Row, window: ParentWindow) {
        if let Some(event) = row.key.event().filter(|_| row.joinable) {
            self.effects.push(Effect::Send(CalendarCommand::Join {
                key: event.clone(),
                window,
            }));
        }
    }

    pub(crate) fn try_again(&mut self) {
        self.effects.push(Effect::Send(CalendarCommand::Refresh));
    }

    /// The user came for this event from outside of the calendar: it is chosen, and on screen as soon as the agenda is. The view
    /// that has it is on its way, unless it is there already.
    pub(crate) fn open_at(&mut self, event: EventKey, calendar: &Calendar, wall: &Wall) {
        match self.find(&event) {
            Some(row) => self.arrive(Some(row), event),
            None => self.came_for = Some(event),
        }
        self.settle(calendar, wall);
    }

    fn arrive(&mut self, row: Option<Key>, event: EventKey) {
        self.reveal = Some(if row.is_some() {
            Reveal::Chosen
        } else {
            Reveal::Now
        });
        self.chosen = row;
        // One that is not there any more: the details say so.
        self.effects.push(Effect::Look(event));
    }

    /// "Today": the agenda at the present time.
    pub(crate) fn open_today(&mut self, calendar: &Calendar, wall: &Wall) {
        self.reveal = Some(Reveal::Now);
        self.settle(calendar, wall);
    }
}

fn now_line(view: &ShownView, words: &Words<'_>, rows: &mut Vec<Row>) {
    if let Some(now) = &view.now {
        let time = words.now(now);
        rows.push(Row {
            spoken_name: format!("Now, {time}"),
            start: time,
            ..Row::new(Key::Now, String::new())
        });
    }
}

/// A meeting's row. `rows` are all of the view.
fn timed(day: Day, event: &EventRow, rows: &[EventRow], words: &Words<'_>) -> Row {
    let (start, end) = match event.time {
        OccurrenceTime::Timed(start, end) => {
            let from_earlier = start < words.wall.start_of(day);
            words::times((start, end), day, from_earlier, words.calendar)
        }
        OccurrenceTime::AllDay(..) => (String::new(), String::new()),
    };
    let overlap = event.overlaps.and_then(|others| {
        let first = rows.get(others.first)?;
        Some(words::overlaps(Some(&first.title), others.more))
    });
    let is_open = event.meaning == Meaning::NotAnswered;
    Row {
        start,
        end,
        online: event.is_online || event.place.online.is_some(),
        place: words::place_and_answer(&calendar_text::place(event), is_open),
        overlap: overlap.unwrap_or_default(),
        joinable: event.joins,
        ..Row::of(Key::Timed(day, event.key.clone()), event, rows, words)
    }
}

/// The next row the keys can stand on, up (`step` -1) or down (1).
pub(crate) fn next(rows: &[Row], row: i32, step: i32) -> Option<usize> {
    let last = i64::try_from(rows.len()).ok()?;
    let step = i64::from(step.signum());
    if step == 0 {
        return None;
    }
    let mut at = i64::from(row) + step;
    while (0..last).contains(&at) {
        let index = usize::try_from(at).ok()?;
        if rows[index].key.can_be_chosen() {
            return Some(index);
        }
        at += step;
    }
    None
}

#[cfg(test)]
#[path = "agenda_view_tests.rs"]
mod tests;
