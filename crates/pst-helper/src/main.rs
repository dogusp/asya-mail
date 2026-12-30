//! `asya-mail-pst`: reads one Outlook data file for Asya Mail, in a process without rights. It is started by Asya Mail and
//! by nobody else.

use std::process::ExitCode;

fn main() -> ExitCode {
    asya_mail_pst_helper::run()
}
