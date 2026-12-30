//! `asya-mail-seal`: started by Asya Mail for one piece of work with signed or encrypted mail, and of no use to anybody
//! else.

use std::process::ExitCode;

fn main() -> ExitCode {
    let worker = asya_mail_seal_helper::prepare();
    asya_mail_confine::helper::run(|_| worker)
}
