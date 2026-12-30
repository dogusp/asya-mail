//! `ShownAccounts`: the QML singleton list model of the strip at the far left, where one chooses whose mail, calendars and contacts are
//! shown (DESIGN §3.49). What it shows is worked out in `shown_accounts_view.rs`; the choice itself is a setting.

use core::pin::Pin;

use asya_mail_core::{Command, Event};
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QString, QVariant};

use super::accounts_view::moved;
use super::acting;
use super::hub;
use super::shown_accounts_view::{Row, position, rows};
use super::sign_in::send;
use super::values::{list_model, text};
use crate::context;
use crate::dispatch::Delivery;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!(<QtCore/QAbstractListModel>);
        /// Qt's base class of list models.
        type QAbstractListModel;

        include!("cxx-qt-lib/qhash.h");
        /// Role numbers to role names.
        type QHash_i32_QByteArray = cxx_qt_lib::QHash<cxx_qt_lib::QHashPair_i32_QByteArray>;
        include!("cxx-qt-lib/qmodelindex.h");
        /// A position in a model.
        type QModelIndex = cxx_qt_lib::QModelIndex;
        include!("cxx-qt-lib/qstring.h");
        /// Qt's string type.
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qvariant.h");
        /// Any value.
        type QVariant = cxx_qt_lib::QVariant;
        include!("cxx-qt-lib/qvector.h");
        /// A list of role numbers.
        type QVector_i32 = cxx_qt_lib::QVector<i32>;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[base = QAbstractListModel]
        #[qml_element]
        #[qml_singleton]
        #[qproperty(bool, shown, READ, NOTIFY)]
        type ShownAccounts = super::ShownAccountsRust;

        /// The rows are others now, or stand elsewhere.
        #[qsignal]
        fn rows_moved(self: Pin<&mut ShownAccounts>);

        /// Words for screen readers ("Moved Sam Lee to position 1 of 3").
        #[qsignal]
        fn announcement(self: Pin<&mut ShownAccounts>, text: QString);

        /// Shows the account of a row alone, or all of them.
        #[qinvokable]
        fn choose(self: Pin<&mut ShownAccounts>, row: i32);

        /// The row of an account, -1 when it has none; the first for no account.
        #[qinvokable]
        fn row_of(self: &ShownAccounts, account_id: &QString) -> i32;

        /// The account of row `from` takes the place of the one of row `to`, here and in Settings.
        #[qinvokable]
        fn move_account(self: Pin<&mut ShownAccounts>, from: i32, to: i32);

        /// Whether folders of this account can take the messages that are being dragged.
        #[qinvokable]
        fn can_open_for(self: &ShownAccounts, row: i32) -> bool;

        /// Shows the folders of an account while messages are dragged, and for -1 what was there before.
        #[qinvokable]
        fn open_for(self: Pin<&mut ShownAccounts>, row: i32);
    }

    unsafe extern "RustQt" {
        #[inherit]
        #[cxx_name = "beginInsertRows"]
        unsafe fn begin_insert_rows(
            self: Pin<&mut ShownAccounts>,
            parent: &QModelIndex,
            first: i32,
            last: i32,
        );
        #[inherit]
        #[cxx_name = "endInsertRows"]
        unsafe fn end_insert_rows(self: Pin<&mut ShownAccounts>);
        #[inherit]
        #[cxx_name = "beginRemoveRows"]
        unsafe fn begin_remove_rows(
            self: Pin<&mut ShownAccounts>,
            parent: &QModelIndex,
            first: i32,
            last: i32,
        );
        #[inherit]
        #[cxx_name = "endRemoveRows"]
        unsafe fn end_remove_rows(self: Pin<&mut ShownAccounts>);
        #[inherit]
        #[qsignal]
        #[cxx_name = "dataChanged"]
        fn data_changed(
            self: Pin<&mut ShownAccounts>,
            top_left: &QModelIndex,
            bottom_right: &QModelIndex,
            roles: &QVector_i32,
        );
        #[inherit]
        fn index(self: &ShownAccounts, row: i32, column: i32, parent: &QModelIndex) -> QModelIndex;
        #[qinvokable]
        #[cxx_override]
        fn data(self: &ShownAccounts, index: &QModelIndex, role: i32) -> QVariant;
        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "roleNames"]
        fn role_names(self: &ShownAccounts) -> QHash_i32_QByteArray;
        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "rowCount"]
        fn row_count(self: &ShownAccounts, parent: &QModelIndex) -> i32;
    }

    impl cxx_qt::Threading for ShownAccounts {}
    impl cxx_qt::Initialize for ShownAccounts {}
}

const ROLES: [&str; 8] = [
    "kind",
    "accountId",
    "letter",
    "badge",
    "needsSignIn",
    "current",
    "hint",
    "spokenName",
];

/// The Rust side of `ShownAccounts`.
#[derive(Default)]
pub struct ShownAccountsRust {
    shown: bool,
    rows: Vec<Row>,
}

list_model!(qobject::ShownAccounts, Row, ROLES, cell);

/// What a row says of a role.
fn cell(row: &Row, role: &str) -> QVariant {
    match role {
        "kind" => text(row.kind()),
        "accountId" => text(&row.account.map(|id| id.to_string()).unwrap_or_default()),
        "letter" => text(&row.letter),
        "badge" => text(&row.badge),
        "needsSignIn" => QVariant::from(&row.needs_sign_in),
        "current" => QVariant::from(&row.current),
        "hint" => text(&row.hint),
        "spokenName" => text(&row.spoken_name),
        _ => QVariant::default(),
    }
}

impl cxx_qt::Initialize for qobject::ShownAccounts {
    fn initialize(self: Pin<&mut Self>) {
        let thread = self.qt_thread();
        hub::attach_shown_accounts(thread.clone());
        if let Some(context) = context::get() {
            context.dispatcher.attach(Box::new(move |event: &Event| {
                let Event::AccountMoved {
                    account,
                    position,
                    count,
                } = event
                else {
                    return Delivery::Delivered;
                };
                let words = moved(account, *position, *count);
                match thread.queue(move |object| object.announcement(QString::from(&words))) {
                    Ok(()) => Delivery::Delivered,
                    Err(_) => Delivery::Gone,
                }
            }));
        } else {
            tracing::error!("ShownAccounts created without an application context");
        }
        self.refresh();
    }
}

impl qobject::ShownAccounts {
    /// The accounts, what is unread in them, or the choice changed.
    pub(crate) fn refresh(mut self: Pin<&mut Self>) {
        let chosen = hub::settings().account_shown;
        let next = acting::with(|acting| rows(&acting.data, chosen));
        if self.rows == next {
            return;
        }
        let who = |rows: &[Row]| rows.iter().map(|row| row.account).collect::<Vec<_>>();
        let is_moved = who(&self.rows) != who(&next);
        self.as_mut().show_rows(next);
        let shown = !self.rows.is_empty();
        if self.shown != shown {
            tracing::debug!(shown, "strip of accounts");
            self.as_mut().rust_mut().shown = shown;
            self.as_mut().shown_changed();
        }
        if is_moved {
            self.rows_moved();
        }
    }

    fn row(&self, row: i32) -> Option<&Row> {
        self.rows.get(usize::try_from(row).ok()?)
    }

    fn choose(self: Pin<&mut Self>, row: i32) {
        if let Some(account) = self.row(row).map(|row| row.account) {
            hub::folders(move |folders| folders.choose_account(account));
        }
    }

    fn row_of(&self, account_id: &QString) -> i32 {
        let account = account_id.to_string().parse().ok();
        let row = self.rows.iter().position(|row| row.account == account);
        row.and_then(|row| i32::try_from(row).ok()).unwrap_or(-1)
    }

    fn move_account(self: Pin<&mut Self>, from: i32, to: i32) {
        if let Some((account, position)) = position(&self.rows, from, to) {
            send(Command::MoveAccount { account, position });
        }
    }

    fn can_open_for(&self, row: i32) -> bool {
        self.row(row)
            .and_then(|row| row.account)
            .is_some_and(|account| acting::with(|acting| acting.could_take(account)))
    }

    fn open_for(self: Pin<&mut Self>, row: i32) {
        let account = self.row(row).and_then(|row| row.account);
        hub::folders(move |folders| folders.peek(account));
    }
}
