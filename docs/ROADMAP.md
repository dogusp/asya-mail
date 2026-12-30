# Roadmap

What Asya Mail is made of and what comes later. What changed in each version is in the [changelog](../CHANGELOG.md). Tasks and
their state are kept outside this repository, in the owner's own notes.

## In the product since 1.0.0

| Phase | Parts |
| --- | --- |
| 1. Microsoft 365 and Outlook.com | M0 skeleton, M1 sign-in, M2 folders and list, M3 reading, M4 actions, M5 writing, M6 search (a first screen of results within 50 ms), D1 and M7 daily use |
| 2. Every other account | Gmail and Google Workspace, IMAP and SMTP, the full calendar with meetings, contacts (Google, CalDAV, CardDAV) |
| 3. Beside them | S/MIME and OpenPGP, rules, import and export |
| 4. Every system | Linux (Flatpak, AppImage, `.deb`, `.rpm`), Windows (`.exe`), macOS (`.dmg`) |

It was used with real accounts at Microsoft 365 and Gmail. The other providers were tested against stand-ins and real server
programs. The macOS package was only built and tried by GitHub's machines.

## Later

- **JMAP**, for Fastmail and others. Fastmail works over IMAP, SMTP, CalDAV and CardDAV until then.
- **Fastmail's sign-in in the browser.** Today it needs an app password.
- **Google's verification.** Google treats full Gmail access as a restricted scope: a public app needs its verification and perhaps
  a yearly security assessment. Until that is settled, Gmail works with an app password or with the user's own Google client.
