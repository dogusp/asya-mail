# Asya Mail: user guide

Asya Mail is a mail program for Linux, Windows and macOS, with a calendar and contacts. It works with Microsoft 365 and
Outlook.com, Gmail and Google Workspace, Yahoo, iCloud, Fastmail and any other mail server. If you come from Outlook, you
will know your way around: the same three panes, and most of the same keys.

> **This is the first release.** It was used with real accounts at Microsoft 365 and Gmail; the other providers were tested against stand-ins and real
> server programs, and the macOS version was not used on a Mac by anybody yet. Keep your provider's own web page at hand for mail that matters. Where the
> guide names buttons on your provider's own pages, they may be called something else by now.

## Contents

1. [Installing](#installing)
2. [Adding an account](#adding-an-account)
3. [The window](#the-window)
4. [Reading](#reading)
5. [Doing things with messages](#doing-things-with-messages)
6. [Folders](#folders)
7. [Search](#search)
8. [Writing](#writing)
9. [Sending, undo and the Outbox](#sending-undo-and-the-outbox)
10. [Automatic replies](#automatic-replies)
11. [Rules](#rules)
12. [Calendar](#calendar)
13. [Contacts](#contacts)
14. [Signed and encrypted mail](#signed-and-encrypted-mail)
15. [Import and export](#import-and-export)
16. [Notifications](#notifications)
17. [Settings](#settings)
18. [Keyboard shortcuts](#keyboard-shortcuts)
19. [Privacy](#privacy)
20. [Removing Asya Mail](#removing-asya-mail)
21. [When something fails](#when-something-fails)
22. [What Asya Mail does not do](#what-asya-mail-does-not-do)

### If you come from Outlook

| In Outlook | In Asya Mail |
| --- | --- |
| Mail, Calendar and People at the side | The buttons at the bottom left, or `Ctrl+1`, `Ctrl+2`, `Ctrl+3` |
| The ribbon | The buttons over the message, the right mouse button, and the command palette (`Ctrl+K`) |
| File → Options | Settings (`Ctrl+,`) |
| Rules and Alerts | Settings → Rules |
| Automatic Replies (Out of Office) | Settings → Automatic replies |
| File → Open & Export → Import/Export | Settings → Import and export |
| Recall a message | There is none. **Undo** after Send works for 10 seconds. |
| "Are you sure?" | Rarely asked. You take things back with **Undo** (`Ctrl+Z`). |

What is on the server stays there. You can use Outlook and Asya Mail side by side with the same account.

## Installing

The packages are on the project's [release page](https://github.com/dogusp/asya-mail/releases/latest) at GitHub, and nowhere else: not in
Flathub, not in the stores of Microsoft and Apple.

| Your computer | Take |
| --- | --- |
| Debian 12 or 13, Ubuntu 24.04 or 26.04 | the `.deb` |
| Fedora 45 or later | the `.rpm` |
| Any other Linux, or if you want Asya Mail in a sandbox | the `.flatpak` |
| Linux, without installing anything | the `.AppImage` |
| Windows 11, or Windows 10 from version 1809 | the `.exe` |
| macOS 14.4 or later, Apple silicon or Intel | the `.dmg` |

On Linux and Windows Asya Mail needs a 64-bit Intel or AMD processor (x86_64).

### Linux

**A keyring.** Asya Mail needs the program that keeps your sign-ins safe. GNOME Keyring, KWallet and KeePassXC (with Secret
Service turned on) all work. Most desktops already have one.

**`.deb`.** Open the file with your software app, or in a terminal, in the folder you saved it in:

```bash
sudo apt install ./asya-mail_*_amd64.deb
```

**`.rpm`.** Open the file with your software app, or:

```bash
sudo dnf install ./asya-mail-*.x86_64.rpm
```

It is made for Fedora. On openSUSE and others take the Flatpak or the AppImage.

**Flatpak.** Open the file with your software app, or:

```bash
flatpak install ./asya-mail-*-x86_64.flatpak
```

A part that Asya Mail shares with other apps comes from Flathub, so Flathub has to be set up on your computer. This is the
way with the strictest limits: Asya Mail then sees none of your files but those you choose.

**AppImage.** Nothing is installed. Allow the file to run (in most file managers: right-click → Properties → Permissions),
then open it. Or:

```bash
chmod +x asya-mail-*-x86_64.AppImage
./asya-mail-*-x86_64.AppImage
```

On Ubuntu 24.04 and later the AppImage can't show formatted messages. Ubuntu doesn't allow it the sandbox that Asya Mail shows
them in, and Asya Mail never does without it. Take the `.deb` or the Flatpak there.

### Windows

You need no administrator rights. Asya Mail is installed for you only.

1. Open `asya-mail-…-setup.exe`.
2. Windows says "Windows protected your PC". Press **More info**, then **Run anyway**.
3. Follow the steps.

![The message of Windows with "More info" opened: "Run anyway" is at the bottom](pictures/windows-smartscreen.png)

**Why does Windows warn?** Because Asya Mail has no paid signature: Windows doesn't know who made it. The warning can come
back with each new version. On a company's computer it may not let you go on. Then only your IT team can allow Asya Mail.

**If there is no "Run anyway"**, Smart App Control may be on. Look in Windows Security → App & browser control. It blocks
programs it doesn't know and has no exception for a single one. It can only be turned off for the whole computer, and then it
no longer protects you from other programs either. You don't have to do that for Asya Mail.

### macOS

1. Open the `.dmg` and drag Asya Mail to Applications.
2. Open Asya Mail. macOS refuses, because Asya Mail has no paid signature.
3. Open System Settings → Privacy & Security. Near the end it names Asya Mail. Press **Open Anyway**. The button is there for
   about an hour after you tried to open Asya Mail.
4. Enter your password, then press **Open**.

<!-- screenshot: macos-open-anyway (System Settings, Privacy & Security, the line about Asya Mail) -->

You do this again after each update. At the first start after an update macOS may also ask for your password. Asya Mail tells you before, in
the card "macOS will ask for your password". Press **Continue**. The question that follows comes from macOS itself: may the new version open
your sign-ins? Type the password you unlock your Mac with and choose **Always Allow**. After **Not now** you can read what is on this computer,
but no new mail comes until you press **Unlock…** over the list.

### Is the file the right one?

The release page has a file `SHA256SUMS`. To compare on Linux, put it beside the package:

```bash
sha256sum --check --ignore-missing SHA256SUMS
```

That says the download is whole. That it was built from Asya Mail's public source, by GitHub and by nobody's own computer, GitHub's
program `gh` can tell for every file, on every system:

```bash
gh attestation verify asya-mail-1.3.0-x86_64.AppImage --repo dogusp/asya-mail
```

### New versions

Asya Mail never looks for a newer version by itself. Press **Check for a new version** in Settings → About, or in the main menu.
Only then it asks GitHub, which learns your internet address and nothing about you or your mail. Asya Mail doesn't download or
install anything: **Open its page** takes you to the new package, and you install it over the old one. Your accounts and mail
stay.

Do look now and then, because newer versions repair security faults. When yours is three months old, Asya Mail says so in About,
and once a month in the status bar.

## Adding an account

At the first start Asya Mail asks for **your email address**. Type it and press **Continue**. Asya Mail finds out what comes next. Or
choose where your mail is: Microsoft, Google, Yahoo, iCloud, Fastmail or Another server. Later accounts are added in Settings →
Accounts → **Add an account**.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="pictures/first-start-dark.png">
  <img src="pictures/first-start-light.png" alt="The first start: a field for the address, and six kinds of account">
</picture>

You can add several accounts. **All inboxes** shows their Inboxes together. The first time, Asya Mail gets the list of all your
mail. In a large mailbox this takes a while. You can read what is already there meanwhile.

### What works with which account

| | Microsoft | Gmail, app password | Gmail, own client | Other servers |
| --- | --- | --- | --- | --- |
| Mail, flags, search | yes | yes | yes | yes |
| Focused and Other, a date on a flag | yes | – | – | – |
| Categories or labels | yes | yes | yes | some |
| Automatic replies | yes | – | yes | – |
| Calendar and contacts | yes | – | yes | when the provider has them (CalDAV, CardDAV) |

What an account can't do isn't shown for it. Its own page (Settings → Accounts → the account's menu → **Account settings…**)
says it under "What works with this account".

### Microsoft 365 and Outlook.com

1. Your browser opens Microsoft's sign-in page. Sign in there. Asya Mail never sees your password.
2. When the page says that you can close it, go back to Asya Mail.

**When your organisation has to approve Asya Mail.** Some organisations let only an administrator allow a new app. Asya Mail then
says "Your organisation needs to approve Asya Mail first". Nothing is wrong with your account.

- Press **Copy message** and send the text to your IT team. It has the app's ID, which they need.
- When they have approved it, press **Try again**.
- If your IT team has registered an app of its own, enter its client ID and tenant ID on the same page and press **Sign in with
  these**.

For the IT team: Asya Mail signs in as the user, with *delegated* permissions of Microsoft Graph. It has no client secret. It asks
for these at the start:

| Permission | What it is for |
| --- | --- |
| `Mail.ReadWrite` | Read, change, move and delete the user's mail |
| `Mail.Send` | Send mail as the user |
| `MailboxSettings.ReadWrite` | Automatic replies, categories and rules |
| `Calendars.ReadWrite` | Show and change the calendar, answer invitations |
| `User.Read` | The user's name and addresses |
| `offline_access`, `openid`, `profile` | Stay signed in |

And for these only when the user does what needs them:

| Permission | When |
| --- | --- |
| `Contacts.ReadWrite` | The user allows contacts |
| `Calendars.ReadWrite.Shared` | The user opens a colleague's calendar |
| `User.ReadBasic.All` | The user searches the company's directory |
| `IMAP.AccessAsUser.All` (Exchange Online) | The user brings in old mail |

"Your organisation's rules don't allow signing in from here" is something else. It is a rule about devices or networks. Only your
IT team can change it; the code on the page helps them.

### Gmail and Google Workspace

Asya Mail asks "How do you want to connect Gmail?". There are two ways. Both are Google's own.

| | With an app password | With your own Google client |
| --- | --- | --- |
| Work for you | One page at Google, one password to copy | Five steps, done once |
| Mail, labels and search | yes | yes |
| Calendar and contacts | – | yes |
| Automatic replies | – | yes |
| "Delete permanently" | yes | – |

**Why isn't it one click?** Google allows that only to apps it has checked. The check takes weeks and is renewed every year.
Asya Mail hasn't been checked yet.

You can begin with an app password. The account's page has **Set it up…** to add your own client later; your mail stays as it is.

**With an app password.** It is a password for Asya Mail alone. Your own Google password stays between you and Google.

1. Press **Open**. Google's app password page opens in your browser. Sign in with the same Gmail address if it asks.
2. Type the name `Asya Mail` there and press Create.
3. Copy the 16 letters, paste them into Asya Mail and press **Add account**. Spaces don't matter.

No such page? Turn on 2-Step Verification at Google first. With a work account or Google's Advanced Protection there may be none;
then use your own Google client.

**With your own Google client.** Google wants every app registered. You register Asya Mail for yourself: free, for this one account,
with no waiting.

1. Press **Open**. Google's page for personal use opens. Sign in with the address you want to add: only it can use the client.
2. Choose **Desktop app**, accept the terms and press **Continue**.
3. Press **Download JSON**. Google shows it only this once.
4. Press **Open** beside "Turn on the Gmail API", and on Google's page press Enable. Do the same for Calendar and People if you
   want your calendar and contacts.
5. Drop the file on Asya Mail, or press **Paste the id and the secret instead**.

Then press **Sign in with Google**. Google asks what Asya Mail may do. Leave every box ticked; what is unticked won't work in Asya Mail.

The file is as good as a key to your client. Asya Mail keeps what it needs in your keyring, not the file. Delete the file afterwards.

<!-- screenshot: google-client (the card with the five steps) -->

If Google says that your organisation has to allow Asya Mail, press **Copy message** and send the text to your IT team.

### Yahoo and AOL

1. Press **Open**. Your provider's Account Security page opens. Use the browser you usually read your mail with.
2. Under External connections, press Create app password. Name it `Asya Mail`, then press Generate password.
3. Copy it, paste it into Asya Mail and press **Add account**.

Yahoo doesn't offer it to every account, and sometimes only after some days in the same browser. Asya Mail can't change that.

### iCloud

Apple gives such a password only with two-factor authentication turned on.

1. Press **Open**. Your Apple Account opens (account.apple.com).
2. Go to Sign-In and Security, then App-Specific Passwords. Generate one and name it `Asya Mail`.
3. Paste it into Asya Mail and press **Add account**.

When you change your Apple password, all of these passwords end. Asya Mail then asks for a new one.

### GMX and Web.de

They keep access for mail apps switched off until you allow it.

1. Press **Open**. In your mailbox go to E-Mail-Einstellungen, then POP3/IMAP.
2. Turn on "POP3- und IMAP-Zugriff erlauben".
3. Type your password into Asya Mail. With two-factor sign-in, make an application-specific password there and use that.

They turn the access off again when no app has used it for a long time.

### Fastmail

Fastmail wants an app password. Make one in Fastmail's own settings, on the page about passwords and security, name it `Asya Mail`,
and give it access to mail, contacts and calendars. Paste it into Asya Mail. Fastmail's Basic plan doesn't allow mail apps.

### Any other provider, or your company's server

Asya Mail looks for the settings at your address's own domain. It never sends your address or a password for this. Then one of
these comes:

- **Your password.** Asya Mail knows this provider. With two-factor sign-in, most providers want an app password here: look for that
  word in your account's security settings.
- **"Is this your mail server?"** The domain has named a server. Go on only if you know that name, because your password goes there.
- **"No settings found".** **Ask** looks in Thunderbird's public list. Its server learns the domain's name and your internet address,
  not your mail address. **Enter…** lets you type the servers yourself.

**Typing the servers.** They stand in your provider's help, under IMAP and SMTP. The usual ports are filled in: 993 for incoming
mail, 465 for outgoing. There is no choice without encryption. The account is added only when both servers have let you in.

**A server inside your company's network**, or at home. Asya Mail goes there only when *you* entered the server, never because a
domain or a network says so. Press **Enter the servers** and compare the names with what your company gave you.

**"Asya Mail can't be sure this is your server"** means that nobody this computer knows vouches for the server. If it is your
company's, ask your IT team to install the company's certificate on your computer. There is no way round this.

**A mail program on this computer**, such as Proton Mail Bridge, makes its own certificate. Asya Mail shows its fingerprint. Compare
it with the one in that program, then press **Trust it**.

**"Which folder is which?"** Some servers don't say which folder is for sent mail, drafts, deleted mail, junk and the archive.
Asya Mail shows its guesses. Correct them and press **Looks right**.

**Calendar and contacts beside such an account.** Asya Mail looks for them by itself. When your password would go to a server it hasn't
been to, it asks you first. If it finds nothing, open the account's page, press **Enter a server…** beside Calendar or Contacts, and
type the server from your provider's help (CalDAV, CardDAV).

### When a password stops working

The account then shows **Enter password** (or **Sign in**) in the folder list and over the messages. Your mail is still here. What
you changed meanwhile waits and goes to the server afterwards.

### Removing an account

Settings → Accounts → the menu of the account → **Remove from Asya Mail**, or press `Delete` on it.

This removes the account from this computer only. Your mail stays on the server. **Undo** is there as long as the message at the
bottom shows. Asya Mail asks first when something would be lost, such as mail that was not sent yet.

## The window

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="pictures/main-window-dark.png">
  <img src="pictures/main-window-light.png" alt="The three panes: folders, the list of messages, the open message">
</picture>

- **Left:** your folders. Favourites are on top. The buttons for Mail, Calendar and Contacts are at the bottom.
- **Middle:** the list of messages.
- **Right:** the message you read.
- **Top:** the search box. At its right are the button for the reading pane and the main menu (the three lines, `F10`): sync now,
  the command palette, automatic replies, import and export, Settings, the keyboard shortcuts, new versions and what Asya Mail is.
  On a Mac all of this is in the menu bar.
- **Bottom:** the status bar. It says whether your mail is up to date.

Drag the lines between the parts to make them wider or narrower. `Ctrl+B` hides and shows the folders.

**Without the reading pane.** `Ctrl+Shift+B`, or its button at the top, hides the part at the right, and the list has all the room.
The arrows then only choose a message: nothing is opened, and nothing counts as read. A click or `Enter` opens it in the list's
place. The arrow at the top left of the message, `Esc` or `Alt+Left` goes back to the list. A double click opens it in its own window
and leaves the list where it is.

**A narrow window** shows one part at a time: the list, then the message. The arrow, `Esc` or `Alt+Left` goes back.

**Closing.** On Linux and Windows Asya Mail ends when you close its last window. It does not go on in the background, so there are no
notifications while it is closed. On a Mac it stays in the Dock, as other apps do; ⌘Q ends it.

### Several accounts

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="pictures/accounts-dark.png">
  <img src="pictures/accounts-light.png" alt="The strip at the far left: All, a letter for each account, and a plus">
</picture>

With two accounts or more, a narrow strip stands at the far left. It has a letter for each account, with the number of unread messages
in its Inbox. Rest the pointer on a letter to see its address.

- **A letter** shows only this account: its folders, its calendars and its contacts. Asya Mail remembers it for the next start.
- **All** shows every account together, as before.
- **Drag a letter** up or down to change the order. A right-click opens the account's menu.
- **The plus** adds another account.

With the keyboard, `F6` goes to the strip, the arrow keys move in it and `Enter` chooses. With one account there is no strip.

### The list

- **Conversations:** a message and its answers are one row. Press `Right` to open it, `Left` to close it.
- **Focused and Other** (Microsoft): what looks important is in Focused. The rest is one press away, in Other. You can turn this off
  for each account in Settings → Mail. In **All inboxes**, the mail of your other accounts stands under Focused.
- **Filters** over the list: All, Unread, Flagged, To me, Has files.
- **Sort and view:** sort by date, sender or subject. Turn conversations and previews on or off. Choose between Comfortable and
  Compact rows.

## Reading

Click a message, or go to it with the arrow keys. A double click or `Ctrl+O` opens it in its own window.

A message counts as read when you open it. Settings → Mail can change this to "After 3 seconds" or "Only when I mark it".

**Who is it from?** The sender's address always stands beside the name. A click on the name opens a small card about the person. The
arrow at the end of the row shows all addresses.

**A name that does not match.** "This name doesn't match the sender's address" is a warning: somebody may be pretending to be someone
else.

**Long conversations.** From ten messages on, Asya Mail shows the unread ones and the last ones. The others are behind one line, for
example "Show 29 more messages". **Oldest first** turns the order round.

**Pictures.** Pictures from the internet are blocked, because loading one tells the sender that you read the message, and when. The
bar over the message has two choices:

- **Show once** shows them this time.
- **Always for…** always shows those of this sender. Settings → Mail → Allowed senders has the list.

**Links.** Point at a link to see its real address in the status bar. When the words of a link name another place than the one it goes
to, Asya Mail says so and does not open it until you press **Open anyway**.

**Attachments.** Click one to open it in its usual program. The button on it saves it. With more than three there is **Save all**.
Asya Mail never opens programs and scripts; it only saves them. Changes you make in an opened attachment are not kept: save the file
first.

**Without a connection** you can read what is on this computer. Asya Mail keeps the text and files of the last 3 months, and you can
change that in Settings → Mail. It fetches them bit by bit. The list always has all messages. The text of an older one comes from the
server when you open it.

## Doing things with messages

Use the buttons over the message, the right mouse button, the keyboard, or the **command palette** (`Ctrl+K`). In the palette you type
what you want: "archive", "dark", or the name of a folder.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="pictures/command-palette-dark.png">
  <img src="pictures/command-palette-light.png" alt="The command palette, with the word "arch" typed">
</picture>

To select several messages, hold `Shift` or `Ctrl` while you click, or press **Select messages** over the list. `Ctrl+A` selects all.

| Action | What happens |
| --- | --- |
| Archive | The message goes to the Archive folder. |
| Delete | It goes to Deleted Items. |
| Delete permanently | It is gone for good. Asya Mail asks first. This cannot be undone. |
| Move | It goes to a folder you choose. You can also drag it there. |
| Flag | It is marked, with a date if you want (Microsoft only). **Flagged** under Favourites has all of them. |
| Categories | It gets a coloured label. Outlook shows the same labels. |
| Snooze | It goes away and comes back later. See below. |
| Mark as junk | It goes to Junk Email. Links and pictures are off there. |
| Move to Focused, Move to Other | It changes the tab. **Always for this sender** does the same with new mail. |
| Always do this with such mail… | It makes a [rule](#rules) from this message. |

Folders have the names your provider gives them: Deleted Items is "Bin" or "Trash" at Google.

**Undo.** `Ctrl+Z` takes back the last action. Press it again for the one before, up to 20. Asya Mail asks beforehand about the few things
that can't be taken back, such as deleting permanently. An account can be brought back only while its message shows.

What you do shows at once and goes to the server right after. Without a connection it waits and goes later.

### Labels in Gmail

- A label is what a category is elsewhere: a message can have several.
- **Archive** takes a message out of the Inbox. You find it in All Mail.
- **Move to…** a label adds the label and takes the message out of the Inbox. Its other labels stay.
- Deleting a label keeps its messages in All Mail.
- The account's page (Settings → Accounts → the account's menu → **Account settings…**) has **Labels in the folder list**: choose there which labels
  you see at the left.
- Gmail's tabs (Social, Promotions and so on) are not shown.

### Snooze

Snooze (`Ctrl+H`) takes a message out of the Inbox until a time you choose. Then it comes back on top, as unread.

- **Asya Mail has to be running** to bring it back. If it is closed at that time, the message comes back the next time Asya Mail starts.
- Until then the message is in a folder called **Snoozed**. You see it in Outlook too.
- Only the computer where you snoozed it knows the time. Asya Mail on another computer does not bring it back.
- **Unsnooze** brings it back now.

## Folders

Right-click a folder to make a new one inside it, rename it, delete it, mark everything in it as read, empty it, or add it to
Favourites. Folders that every mailbox has, such as Inbox, keep their names and cannot be deleted.

## Search

Press `Ctrl+E` and type. Results come while you type, from all accounts and folders.

Asya Mail searches the mail on this computer first. The end of the list says how far back that goes.
**Search on the server** also asks your provider, which knows all your mail.

The buttons over the results narrow them down: From, Date, Folder, Unread, Flagged, Has files. `Esc` closes the
search.

You can also type the filters:

| Type | To find |
| --- | --- |
| `budget` | "budget", and words that begin with it, such as "budgets" |
| `"site plan"` | exactly these words, in this order |
| `-draft` | messages without this word. A `-` works before a filter too. |
| `from:mara` | mail from Mara. An address works too. |
| `to:sam`, `cc:sam` | mail to Sam |
| `subject:offer` | the word in the subject |
| `has:attachment` | mail with files |
| `attachment:plan` | mail with a file of this name |
| `is:unread`, `is:read`, `is:flagged` | what the names say |
| `in:projects` | mail in this folder |
| `account:sam@example.com` | mail in this account |
| `category:travel` | mail with this category |
| `before:2026-12-01`, `after:2026-12-01`, `on:2026-12-01` | mail from before, after or on this day |
| `larger:5mb`, `smaller:100kb` | mail by its size |

Dates can be words too: `on:yesterday`, `after:last week`, `on:last 7 days`, `before:7d`, `on:december`.

Everything you type has to be true: `from:mara budget is:unread` finds unread mail from Mara about the budget.
Capital letters and accents do not matter.

In the calendar the same box looks for [events](#finding-an-event), and in the contacts for people.

## Writing

- **New mail** (`Ctrl+N`) and **Forward** open a window of their own.
- **Reply** and **Reply all** open over the message you answer. **Open in its own window** moves the answer out.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="pictures/answer-dark.png">
  <img src="pictures/answer-light.png" alt="An answer being written above the message it answers">
</picture>

**People.** Type a name or an address. Asya Mail suggests your contacts and groups first, then people from the mail on this computer. The last line
searches your company's directory, but only when you choose it: what you type goes nowhere by itself. The first time, the browser asks for the permission.

A group stays one name in the field, and everybody in it gets the mail. Click it, or press `Enter` on it, to see who that is or to leave somebody out.

**Text.** You can use bold, italic, underline, lists, quotes, links, pictures and ten colours. Pasted text keeps its form but loses its
fonts and colours. `Ctrl+Shift+V` pastes only the words. `Ctrl+K` makes a link of the words you have selected.

**Files.** Press **Attach**, or drop files on the window. One file can be at most 150 MB. Your mailbox may allow less.

A saved message (`.eml`) can name people in Bcc, and whoever gets the file could read them. Asya Mail asks about it above the text: **Take them
out** changes only the copy that you send, **Leave them in** sends the file as it is. Nothing goes before you have chosen. A signed message can't be
changed without breaking its signature, so you can only leave it as it is or remove the file. A message that you drag out of Asya Mail onto your mail
always goes without its Bcc.

Until you have chosen, the file is only on this computer: the draft that you see on your phone or on another computer doesn't have it yet.

**Spelling.** Words that Asya Mail does not know get a wavy line. Right-click one for suggestions, or to add it to the dictionary. The
dictionaries are those of your computer (on Linux their packages are usually called "hunspell"). Settings → Writing has the languages.
Your text is not sent anywhere for this.

**Drafts.** Asya Mail saves while you write, on this computer and on the server. You can go on in Outlook on another device. Closing the
window keeps the draft. **Discard draft** throws it away, and has Undo. A draft marked **On this computer**, in Drafts or among search
results, has not reached the server yet, for example because you are offline. You can open it and delete it like the others.

If the draft was changed on another device too, a bar says so. You choose which one to keep. Asya Mail also tells you when a draft was sent or deleted
on another device meanwhile.

At Gmail an old copy of a draft can stay in Drafts when the connection breaks just before you press Send. It is never sent. Delete it.

**Signatures** are in Settings → Writing. For each account you choose one for new messages and one for replies and forwards. In a new mail
you can change it beside your address. Signatures stay on this computer; those you made in Outlook are not taken over.

## Sending, undo and the Outbox

Press **Send** or `Ctrl+Enter`.

Asya Mail asks first when the subject is empty, or when your text speaks of a file and there is none.

**Undo send.** After Send, the message waits 10 seconds. Press **Undo** or `Ctrl+Z` in that time and it opens again. Settings → Writing
changes the time: off, 5, 10, 20 or 30 seconds. If you close Asya Mail in that time, the message is sent right away.

**The Outbox** is under Favourites while a message waits there.

- **Goes by itself:** messages that wait for the connection or for a file. You need to do nothing. They wait through a restart too, but
  they go only while Asya Mail runs.
- **Needs you:** messages that could not be sent. Open one to see why, and what you can do.

**"We don't know if this was sent"** means that the connection broke while the server was taking the message. Asya Mail has looked in your
sent mail and did not find it. Some servers keep no copy there, so look yourself or ask the recipient. Asya Mail never sends such a message a
second time by itself.

## Automatic replies

Settings → Automatic replies. They answer for you while you are away. Your provider sends them, so they work while Asya Mail is closed. You
need a Microsoft account, or Gmail with your own Google client.

1. Choose **On**, or **Between two dates**.
2. Write the text. A Microsoft work account has one for your organisation and one for everyone else. The others have one text.
3. At a work account, choose who else gets a reply: anyone, only your contacts, or nobody.
4. Press **Turn on**.

This page has a button to save, because other people read what you write there. A bar over the message list reminds you while the replies
are on. You need a connection to change them. Gmail can be set to answer only your contacts or your organisation. Asya Mail says when it is, and
you change that at Google.

## Rules

A rule sorts new mail for you. Settings → Rules has them, one account at a time.

**The quickest way.** Right-click a message and choose **Always do this with such mail…**. Say which mail you mean (its sender, words in its
subject) and where it goes. Then press **Make the rule**. The messages that are here already go along if you leave that box ticked. **Undo**
takes back both.

**New rule…** has everything: conditions ("all of these" or "one of these"), exceptions, and what to do. A rule can move, copy, flag, give a
category or a label, mark as read or as important, or delete. Deleted means moved to Deleted Items, never gone for good.

![The list of rules, each with what it looks for and what it does](pictures/rules.png)

**The order counts**, except at Google. Rules go from top to bottom. Drag them, or press `Alt+Up` and `Alt+Down`. **Then no other rule** stops
after this one.

**Where rules run**

| Account | Where |
| --- | --- |
| Microsoft 365, Outlook.com | At Microsoft, always, also while your computer is off |
| Gmail, Google Workspace | At Google, always. What Google can't do runs on this computer; the rule says so. |
| Every other | On this computer, while Asya Mail is running. Mail that came meanwhile is sorted at the next start. |

Rules look at new mail in the Inbox. Junk is sorted out before, and stays so.

**If you use rules in Outlook on a computer, read this first.** Microsoft warns that changing rules outside Outlook can delete two kinds: rules
you switched off there, and rules for mail you send. Asya Mail isn't shown them, so it can't keep them. It asks before the first change. To save
them, use classic Outlook: File → Manage Rules & Alerts → Options → Export Rules. If you never made rules in Outlook on a computer, this doesn't
concern you.

- Asya Mail makes **no forwarding rules**. It shows those that were made elsewhere.
- A rule with a lock was made elsewhere and has a part that Asya Mail can't show. Change it where it was made.
- At Google, the names of rules and the rules you switch off are only on this computer.

## Calendar

`Ctrl+2` shows your calendar, `Ctrl+1` goes back to your mail. All accounts that have a calendar are in it together.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="pictures/calendar-work-week-dark.png">
  <img src="pictures/calendar-work-week-light.png" alt="The work week, with three calendars in their own colours">
</picture>

- **Views:** Day, Work week, Week, Month and Agenda, at the top right. The agenda is a list of the next days.
- **Today** goes to the present day. A click in the small month at the left goes to that day. `Ctrl+G` goes to any date: type "4 jan",
  "tomorrow" or "week 2".
- **More**, beside the views, has taller and lower hours, week numbers and a second time zone.
- **How an event is drawn** says what you answered: filled is busy, striped is maybe, a dashed outline is not answered yet. Its colour is that of
  its calendar.

A click on an event shows the most important things about it, with the buttons for what you can do. `Ctrl+O` or a double click opens it in its own
window, with its description, its files and who has answered.

**Without a connection** you see what is on this computer, and you can change it. What waits has a small sign and goes out later.

### Your calendars

They are at the left, under their accounts. The box beside one shows or hides it. Its menu shows only this one, changes its colour, renames or
deletes it, or makes it the one for new events. An account's menu has **New calendar…**.

An account's main calendar can't be deleted, because invitations arrive there. You can hide it. Deleting another one asks first and says what goes
with it; it can't be undone. A calendar that somebody shares with you can be taken out of your list; its owner still has it. Calendars you can only
read have a lock.

### A new event

**Quickly.** Click a free time, or go there with the arrows, and type. Asya Mail reads days and times: "Lunch with Sam fri 12:30-13:15" becomes
"Lunch with Sam" on Friday from 12:30 to 13:15. `Enter` saves. Names in the title never become invitations.

**With everything.** Press **New event**, or **More options** while you type. There you find people, place, repeat, time zone, reminder, category
and files.

**A meeting** is an event with people in it. The button is then **Send** instead of **Save**.

- **When everybody can** shows when the others are free and suggests three times, where your account can ask. A "?" means that it isn't known.
  Asya Mail warns when somebody can't, or when the time overlaps with something of yours. You can send all the same.
- An online meeting (Teams or Google Meet) can be added where your account has one. In another account, type your link under Where.
- There is no list of your company's rooms. Rooms you used before are suggested.
- **Files** can be attached only in your own calendars at Microsoft, up to 150 MB each. For any other calendar, put a link into the text.
- What a calendar can't keep is said before you save, for example "This calendar can't keep the category."
- If you close the window before you send, the event stays as a draft, on this computer only.

### Who is told, and when

What tells other people waits for the [Undo send](#sending-undo-and-the-outbox) time, as mail does. The message at the bottom says how many people
are told, and has **Undo**.

Microsoft and Google send the invitations themselves, and so do many calendar servers. Where the server doesn't, Asya Mail writes the mails.

**"Who should tell the others?"** A few calendar servers don't say whether they send invitations themselves. You choose: by mail from Asya Mail, or
nobody is told. **Always do this for…** remembers it for the account, and its page (Settings → Accounts) changes it. When you chose nobody, Asya Mail
writes to nobody, and asks before it saves something the server might tell people about.

**"Were the others told?"** The connection broke at the wrong moment, and nobody can say. The event is saved. Asya Mail sends nothing again by itself,
because people could get it twice.

**Mails about meetings can't be encrypted**, neither those of Asya Mail nor those of your provider.

### Changing and cancelling

Drag an event to move it. Drag its lower edge to make it longer or shorter. With the keyboard: `Ctrl+Shift` and the arrows, then `Enter`.

**An event that repeats** asks what you mean: **Only this one**, **This one and all later ones** or **The whole series**. When something would be lost,
such as what is different in single meetings, people's answers or the link, Asya Mail lists it before it changes anything. At Microsoft a series with
meetings that were called off can sometimes not be changed from one day on; Asya Mail then says what you can do instead.

**Somebody else changed it too?** Asya Mail never overwrites that in silence. **Take that over** or **Keep mine**.

**Cancelling a meeting** with people asks once, because you may want to add a message: **Cancel the meeting** or **Keep it**. `Delete` on somebody
else's meeting declines it.

**Another time for a meeting?** Beside **Undo** there is **Add a message**: it opens a mail to everybody who is told.

### To another calendar

Drag the event onto the calendar at the left, or press `Ctrl+Shift+V`. An event that repeats goes as a whole.

Within one account, Google and calendar servers move an event as it is. Everywhere else, and always at Microsoft, it is made anew there and deleted
here. With people in it they then get two mails, an invitation and a cancellation, and are asked again. Asya Mail says so first, and what doesn't come
along, such as files or the link.

If the connection breaks half-way, the event can be in both calendars for a while on your other devices, but never in none. Asya Mail goes on by itself.
If the move can't be made, the event says why, with **Try again** where that can help. After a day Asya Mail also tells you that a move isn't over.

You can also choose another calendar in the event's form. Save your other changes first: the move happens at once.

**Copy to my calendar** is offered for an event you can only read. The copy is yours alone: its people and files don't come along.

### Invitations

A message with an invitation has **Accept**, **Maybe** and **Decline**, and says whether you are free then. Your answer goes out after 10 seconds,
so you can undo it. It works with every kind of account. Where the account has no calendar, your answer goes by mail and nothing is put into a calendar.

**Propose a new time** asks the organiser for another one. Choose a day and a time: Asya Mail says whether you are free then, and the meeting stays
as long as it is. It goes with a Maybe, which keeps the meeting in your calendar, or with a Decline, which takes it out. You can add a note. The
button isn't there with an Outlook.com account, when the organiser doesn't allow it, or for meetings that repeat, last whole days or are over. Reply to the
mail instead.

You can do the same in the calendar: **Propose a time** is on the event, and dragging somebody else's meeting to another time opens it with that
time chosen. The meeting itself stays where it is until its organiser moves it.

When somebody proposes another time for your own meeting, **Move it** takes it and tells everybody.

**"Asya Mail can't tell whether this really came from…"** Most mail servers and Gmail don't prove who sent a mail. That is usual and no reason to
worry. Your calendar then changes only when you press a button. When there is a warning sign, something doesn't fit: ask the organiser, by phone
and not by answering.

### The next meeting, and reminders

The card under the folders shows your **next meeting**. **Join** appears 15 minutes before the start. It is there for Microsoft Teams, Zoom, Google
Meet, Webex and GoTo Meeting. For others, use the link in the invitation.

**Reminders** come at the time the event asks for, as a notification and on the card. **Snooze** brings one back a little later. When more than three
come at once, the others are in one notification, and it opens the list of them.

**Reminders come only while Asya Mail runs.** What came while it was closed is shown together at the next start. Your own calendars remind you also
while they are hidden. A colleague's calendar never does.

### Finding an event

`Ctrl+E` in the calendar. Asya Mail looks one year back and one year ahead, in every calendar that is on. What is coming stands first. **Calendar** and
**Date** over the results narrow them down. `Esc` goes back.

### A colleague's calendar

At a Microsoft work account: the account's menu in the calendar → **Open a shared calendar…**. The first time, Microsoft asks for one more
permission in your browser. How much you see is up to your colleague; often it is only when they are busy. **Ask Mara for more…** writes the mail for
you. At Google, a calendar that somebody shares with you comes into the list by itself.

### What differs between accounts

| | Microsoft work | Outlook.com | Google, own client | Calendar servers (CalDAV) |
| --- | --- | --- | --- | --- |
| When others are free | yes | – | yes | some |
| Link for an online meeting | where the calendar has one | where the calendar has one | Google Meet | – |
| Files | yes | yes | – | – |
| Message when cancelling | yes | yes | – | where Asya Mail writes the mails |
| Propose a new time | yes | – | from the message | from the message |
| A colleague's calendar | yes | – | comes by itself | – |
| Categories | yes | yes | – | without colours |

## Contacts

`Ctrl+3` shows your contacts. They come from your accounts and are the same on your phone.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="pictures/contacts-dark.png">
  <img src="pictures/contacts-light.png" alt="The list of contacts, and one of them opened">
</picture>

**If it asks for a permission.** For a Microsoft account, press **Allow contacts** the first time. Gmail needs your own Google client.

- **New contact** (`Ctrl+N`) adds somebody. "Keep in" says in which account.
- **Edit** is `F2`, **Write mail** is `Ctrl+R`. `Delete` asks nothing, and `Ctrl+Z` brings the person back.
- **Find somebody:** type the first letter in the list, or search with `Ctrl+E`.
- **Favourites** are the people with a star.
- **Written to, not saved** has people you wrote to who are not in your contacts. Asya Mail never saves anybody without being asked.
- **Groups…** puts somebody into groups or takes them out, and makes new ones. You can write to a group all at once, from its page. Everybody sees the
  others' addresses, unless you put the people in Bcc.
- **Somebody who is in two accounts** is shown as one. **Separate** shows them as two again.
- **Find duplicates…**, in a person's More menu, looks for the same person twice in one account. **Make them one** joins them.

**From a message.** Click the sender's name. The small card has their address and phone, and **Write mail**. For somebody new it has **Add to
contacts**.

**Your company's directory** is under the company's name (Microsoft and Google work accounts). It is asked only when you search there, and so is
its permission. It gives names and addresses, no phone numbers or jobs.

**At Microsoft**, a person can have three email addresses at most. Outlook's contact lists can't be read by other apps. Only Google keeps the stars in
your account; those of others stay on this computer, so your phone doesn't show them.

**Without a connection** you can do all of this except search the directory. Changes wait, with a small sign beside the name.

## Signed and encrypted mail

Most mail needs none of this. The connection to your provider is always encrypted.

- **Encrypted** mail can be read only by those it is for. Not even your provider can read it.
- **Signed** mail shows who wrote it and that nobody changed it on the way.

To write encrypted mail, both sides need a **key**. To sign, only you do. A company often gives out **certificates**, which do the same. Asya Mail knows
both kinds (OpenPGP and S/MIME) and
chooses the right one.

### Your first key

Settings → Encryption → **Set up…** beside the account.

1. Choose **Make a new key**, which suits private mail, or **I have a key or certificate** (`.asc`, `.gpg`, `.p12`, `.pfx`). For work, ask your
   company before you make a key.
2. **Save the backup.** Choose a passphrase of at least 12 characters and write it down on paper. Four or five words that don't belong together
   are good. Press **Save the backup…** and save the file somewhere other than on this computer, such as a USB stick.
3. Leave **Send it along with my messages** ticked, so that others can write to you encrypted. The key then goes with each message that you sign or
   encrypt, and with no other. **Put it on the public list** (keys.openpgp.org) is
   off: with it, anybody who knows your address finds your key.

<!-- screenshot: encryption-backup (step 2) -->

> **Without the backup, a lost key is lost for good.** If this computer breaks and there is no backup, nobody can open your encrypted mail again:
> not Asya Mail, not your provider.

**The backup later.** Settings → Encryption → **Manage** → **Save again…** saves it once more. If you pressed **Later**, Asya Mail reminds you after a
week, and then once a month until there is a backup. To use the key on another computer, choose **I have a key or certificate** there and take the backup file.

**Keep old keys.** Old mail can be read only with the key it was encrypted for. **Remove…** asks first, because nothing brings a key back.

### Writing

**Encrypt** (`Ctrl+Shift+Y`) in the writing window encrypts and signs. The arrow beside it has "Sign only". The button is there only when the account
has a key. The bar under it says who will be able to read the message.

- Asya Mail encrypts by itself only in two cases: when you answer an encrypted message, and for people you chose under "Always encrypt to these people".
- When everybody can read it, the bar offers **Encrypt**. Settings → Encryption → "Offer to encrypt when everybody can read it" switches that off.
- **Settings → Encryption → "Sign every message"** signs what you write from every account with a key, without encrypting it. A signed draft stays on
  this computer until it is sent. "Neither" beside Encrypt leaves the signature out of one message, and mails about meetings are never signed.
- The other side needs a key of the same kind. One message can't be encrypted for a key and a certificate at once: write to them separately.
- When a key you had compared is replaced by a new one, Asya Mail asks before it encrypts to it: **Compare the key…** or **Encrypt with it anyway**.
- When a key is missing, nothing is sent. **Find a key…** looks for it. **Send without encryption** is your own decision each time.
- **Find a key…** asks nobody until you press **Look**. Then the other side's mail server and keys.openpgp.org learn which address you look for.
- The draft is saved encrypted too. If you switch Encrypt on later, Asya Mail removes the readable draft from the server; your provider may still have it
  in its own backups.

### Reading

An encrypted message has a lock in the list. Asya Mail opens it only when you read it. The marks under the sender say what is so; press one to learn
more.

| Mark | What it means |
| --- | --- |
| "Encrypted" | Only those it was written for can read it. |
| "Signed by …" | It comes from this person and wasn't changed. |
| "Signed, key not checked" | It is signed, but nobody has compared the key yet. Press **Compare the key…**. |
| "Signed, certificate not checked" | Nobody you trust vouches for the certificate. If your company gives them out, press the mark, then **Trust your company's certificate…**. |
| "Signed with a new key" | The person used another key before. Ask them, by phone and not by answering, before you trust it. |
| "Signature doesn't match" | The message was changed after it was signed. A mailing list that adds a footer does that, and so does a forger. |
| "Signed by somebody else" | The signature is not the sender's. Don't answer, pay or open files before you have asked. |
| "Signature can't be checked" | Asya Mail can't say whether it is right. Treat the message like one that isn't signed. |

**Comparing a key.** Call the person and read the groups of letters and digits to each other. If they are the same, press **They match**. Don't ask by
mail: whoever sent a wrong key would answer that too.

**The keys of others** are in Settings → Encryption → People's keys → **Show**. There you compare a key, remove it, or switch on that you always encrypt
to this person. **Add from a file…** brings in a key that somebody gave you.

**Your company's certificate.** When your company vouches for its people itself, the same **Add from a file…** takes the company's certificate. Asya Mail
then trusts everything the company has issued. Do this only if your company gave you the file, and compare the groups with those it tells you.

Pictures from the internet are never shown in encrypted mail.

### What it can't do

- **Hide who wrote to whom, when, and how much.** Mail servers need that.
- **Hide blind copies from your own mail server.** The copy in your Sent folder can name them too.
- **Always hide the subject.** With a key it is hidden, with a certificate it isn't.
- **Protect what the others do with it.** They can pass it on.
- **Help when a key is lost** and there is no backup.
- **Be read on your phone or in the browser**, unless your key is there as well.
- **Send large files at Microsoft.** An encrypted message there takes about 2 MB of files.
- **Encrypt mails about meetings**, such as invitations and answers. They go out readable, also to people you always encrypt to.
- **Use smart cards, security keys or keys that stay in GnuPG.** Save such a key as a file and bring that in, if you can. Microsoft's own encryption
  opens in your browser.

### On this computer

- **Your keyring keeps the passphrase**, so you are not asked. Settings → Encryption → "Ask for the passphrase" changes that: after 15 minutes, when
  Asya Mail starts, or every time. Locking the screen does not lock your key.
- **Search finds encrypted mail by sender, date and subject**, not by its text. The subject of an encrypted message you have opened is kept readable
  on this computer, as the rest of your mail is.
- **Settings → Encryption → "Find encrypted mail by its text"** finds it by its words too. It is off at first, because it has a price: Asya Mail then
  keeps the text of each encrypted message you open, and whoever can open your files on this computer could read it. Messages you opened before are
  found once you open them again. Switching it off deletes the kept text at once. It also goes when you remove the key it was opened with, and with its
  account.
- **What you wrote before you switched Encrypt on** may stay on this computer's disk for a while, though Asya Mail deletes it.
- **While you read an encrypted message, its text is in your computer's memory.** Asya Mail asks the system not to write your keys to the disk. It
  cannot promise that for everything, and when the computer hibernates, all of its memory is written to the disk. Only an encrypted disk protects
  you there. If your messages must stay secret from someone who may get hold of this computer, encrypt its disk.

## Import and export

Settings → Import and export.

### Bringing in old mail

Press **Choose files…** or **Choose a folder…**.

| From | Take |
| --- | --- |
| Outlook | a `.pst` file |
| Thunderbird | its profile folder, or `.mbox` files |
| Gmail | Google Takeout. Unpack it first and choose the folder. |
| Apple Mail | an exported folder |
| Calendars, contacts | `.ics` and `.vcf` files |
| Single messages | `.eml` files. A double click only opens one. |

You can also drop `.eml` and `.mbox` files on a folder.

**From Outlook.** In classic Outlook: File → Open & Export → Import/Export → Export to a file → Outlook Data File (.pst). Close Outlook before you bring
the file in. If the file has a password, Asya Mail asks for it. It doesn't keep it, so after a restart it asks again. A file that ends in `.ost` is
Outlook's working copy and can't be used: export a `.pst` instead.

1. Choose what comes in. Deleted mail and junk are left out at first. **Compare the numbers with your old program.**
2. Choose the account. The mail goes into a new folder, such as "Imported from old-mail", events into a new calendar and contacts into a new
   group, where the account can have them.
3. Press **Bring in**. Asya Mail does this in the background. You can pause it, and it goes on after a restart.

<!-- screenshot: import-result (with a list of what is missing) -->

**What to know**

- Old mail goes **into an account**, so it needs room there. There is no place for it on this computer alone.
- Everything comes in as read, with its old date. Messages that are in the new folder already are left out; those in other folders come in again.
- **Nobody gets an invitation** from imported meetings. At Microsoft they come in without their guests, whose names stand in the description.
- Tasks, notes and Outlook's journal are not brought in.
- **From Gmail in another language:** Asya Mail asks once what the labels mean. Its guesses are filled in; please check them.
- **Microsoft** asks for one more permission, in your browser.
- **It can take long.** Google takes about 450 MB a day. Asya Mail tells you beforehand.
- At the end you see what couldn't be read, message by message. **Save the list…** keeps it.
- **Keep your old file.** Asya Mail tells you about holes in a file and about most copies that were not finished. Some damage cannot be noticed, and
  whole messages can be missing without a word. That is why you should compare the numbers.
- For 30 days, **Details** → **Remove them…** takes out again what came in. A few servers don't make that possible; Asya Mail says so before it begins.

**Into Outlook.com** you have to switch on IMAP once. Asya Mail shows you how when it is needed:

1. Open Outlook.com → Settings → Mail → Forwarding and IMAP.
2. Under "POP and IMAP", switch on "Let devices and apps use IMAP". POP can stay off.
3. Press Save, go back to Asya Mail and press **Try again**.

At a company or school only an administrator can allow it. **Copy message** has the text for your IT team.

### Saving as files

**Save…** makes a copy of an account that other programs can read: all folders or some, all days or some. Everything stays where it is, and Asya Mail
never writes over a file of yours.

| What | As |
| --- | --- |
| Mail | One file for each folder (`.mbox`), best for a backup or another mail program; or one file for each message (`.eml`) |
| Calendars | One `.ics` file each |
| Contacts | One `.vcf` file |

The days are for mail only; calendars and contacts are saved whole. Everything that couldn't be saved, or that such a file can't hold, is named at
the end. Drafts that are only on this computer aren't saved.

Whoever gets these files can read them. Encrypted messages stay encrypted. Microsoft puts each message together anew when it hands it out, so its
file is not exactly the message that once arrived.

For a single message use **Save as file…** in its menu, or drag it into your file manager. With a large one, keep holding it outside the window until
the pointer shows that it can be dropped.

### Opening a message that is a file

Open an `.eml` with Asya Mail from your file manager. It gets a window of its own, where you can answer it, forward it or copy it to a folder. It is
treated like any mail from the internet, and its sender hears nothing of it.

## Notifications

Asya Mail tells you about new mail in the Inbox, about mail that could not be sent, and about events. With Focused and Other on, only Focused mail is
told of. You see nothing for the list you are looking at, and nothing for a message that you send to yourself. A message from one of your accounts to
another is told of like any other.

Where your system shows buttons, you can archive a message or mark it as read from the notification.

Settings → Notifications turns them off, or shows less: only the sender, or only that there is new mail. On Windows and macOS the number of unread mail
stands on Asya Mail's icon; you can switch that off too.

## Settings

Open them with `Ctrl+,`. Changes apply at once.

| Page | What is there |
| --- | --- |
| Accounts | Add, order, sign in again, remove, each account's own page |
| Appearance | Light or dark, accent colour, density, text size (90 to 150 %), motion, the desktop's title bar (Linux) |
| Mail | Conversations, previews, when a message is read, what opens next, Focused and Other, allowed senders, how long text and files are kept, free up space, mail links |
| Rules | [See above](#rules) |
| Calendar | Working days and hours, first day of the week, week numbers, second time zone, and for new events their calendar, reminder and online meeting |
| Writing | Signatures, undo send, spelling |
| Encryption | [Your keys](#signed-and-encrypted-mail), and those of others |
| Automatic replies | [See above](#automatic-replies) |
| Notifications | New mail, what is shown, reminders, the next meeting card |
| Import and export | [See above](#import-and-export) |
| Keyboard | All shortcuts. They cannot be changed. |
| About | Version, new versions, details for a report, licences |

**Mail links.** A click on a mail address on a web page can open Asya Mail. Your system decides that. Settings → Mail → **Show me how** has the steps.

## Keyboard shortcuts

`?` shows them in Asya Mail. Every command, also those without a key, is in the command palette (`Ctrl+K`). On a Mac, ⌘ takes the place of `Ctrl`; the
[exceptions](#on-a-mac-and-on-windows) are below.

<!-- The tables between the two marks are checked against the code by crates/core/tests/guide.rs. -->
<!-- shortcuts: start -->

**Messages**

| Action | Keys |
| --- | --- |
| Archive | `Backspace` |
| Delete | `Delete` |
| Delete permanently… | `Shift+Delete` |
| Move to… | `Ctrl+Shift+V` |
| Snooze… | `Ctrl+H` |
| Flag | `Insert` |
| Mark as read | `Ctrl+Q` |
| Mark as unread | `Ctrl+U` |
| Undo | `Ctrl+Z` |
| Open in its own window | `Ctrl+O` |

**Writing**

| Action | Keys |
| --- | --- |
| New mail | `Ctrl+N`, `Ctrl+Shift+M` |
| New event | `Ctrl+Shift+A` |
| New contact | `Ctrl+Shift+C` |
| Reply | `Ctrl+R` |
| Reply all | `Ctrl+Shift+R` |
| Forward | `Ctrl+F` |

**Go to**

| Action | Keys |
| --- | --- |
| Search | `Ctrl+E`, `F3` |
| Go to Inbox | `Ctrl+Shift+I` |
| Go to folder… | `Ctrl+Y` |
| Next message | `Ctrl+.` |
| Previous message | `Ctrl+Shift+.` |
| Focused or Other | `Ctrl+Tab` |
| Other or Focused | `Ctrl+Shift+Tab` |
| Next pane | `F6` |
| Previous pane | `Shift+F6` |
| Mail | `Ctrl+1` |
| Calendar | `Ctrl+2` |
| Contacts | `Ctrl+3` |

**Folders**

| Action | Keys |
| --- | --- |
| New folder | `Ctrl+Shift+E` |
| Rename folder | `F2` |

**Window**

| Action | Keys |
| --- | --- |
| Command palette | `Ctrl+K`, `Ctrl+Shift+P` |
| Folder list | `Ctrl+B` |
| Reading pane | `Ctrl+Shift+B` |
| Main menu | `F10` |
| Sync now | `F9`, `F5` |
| Zoom in | `Ctrl++`, `Ctrl+=` |
| Zoom out | `Ctrl+-` |
| Actual size | `Ctrl+0` |
| Settings | `Ctrl+,` |
| Keyboard shortcuts | `?`, `Ctrl+?`, `F1` |

**Calendar**

| Action | Keys |
| --- | --- |
| New event | `Ctrl+N` |
| New meeting | `Ctrl+Shift+Q` |
| Day | `Ctrl+Alt+1` |
| Work week | `Ctrl+Alt+2` |
| Week | `Ctrl+Alt+3` |
| Month | `Ctrl+Alt+4` |
| Agenda | `Ctrl+Alt+5` |
| Today | `Ctrl+T` |
| Go to a date | `Ctrl+G` |
| Earlier | `Ctrl+Left` |
| Later | `Ctrl+Right` |
| A week back | `Alt+Up` |
| A week on | `Alt+Down` |
| A month back | `Alt+PgUp` |
| A month on | `Alt+PgDown` |
| Next event | `Ctrl+.` |
| Previous event | `Ctrl+Shift+.` |
| Open in its own window | `Ctrl+O` |
| Change the title | `F2` |
| Delete, cancel or decline | `Delete` |
| Shorter | `Shift+Up` |
| Longer | `Shift+Down` |
| Move it earlier | `Ctrl+Shift+Up` |
| Move it later | `Ctrl+Shift+Down` |
| Move it a day back | `Ctrl+Shift+Left` |
| Move it a day on | `Ctrl+Shift+Right` |
| Move to a calendar… | `Ctrl+Shift+V` |
| Taller hours | `Ctrl++` |
| Lower hours | `Ctrl+-` |
| Send or save | `Ctrl+Enter` |
| Close and keep | `Ctrl+W` |

**Contacts**

| Action | Keys |
| --- | --- |
| New contact | `Ctrl+N` |
| Write to the person | `Ctrl+R` |
| Edit | `F2` |
| Delete | `Delete` |
| Save | `Ctrl+S` |

**Rules**

| Action | Keys |
| --- | --- |
| Move up | `Alt+Up` |
| Move down | `Alt+Down` |
| Switch it on or off | `Space` |
| Edit | `Enter` |
| Delete | `Delete` |
| Save | `Ctrl+S` |

<!-- shortcuts: end -->

**In the message list**

| Action | Keys |
| --- | --- |
| Move | `Up`, `Down`, `Page Up`, `Page Down`, `Home`, `End` |
| Select more | `Shift+Up`, `Shift+Down` |
| Select or leave out this one | `Ctrl+Space` |
| Select all | `Ctrl+A` |
| Open or close a conversation | `Right`, `Left` |
| Go to the message | `Enter` |
| Scroll the message | `Space`, `Shift+Space` |
| Menu | `Menu`, `Shift+F10` |

**In the folder list**

| Action | Keys |
| --- | --- |
| Open the folder | `Enter` |
| Delete the folder | `Delete` |
| Move an account or a favourite | `Alt+Up`, `Alt+Down` |

**While writing**

| Action | Keys |
| --- | --- |
| Send | `Ctrl+Enter`, `Alt+S` |
| Save the draft now | `Ctrl+S` |
| Close and keep the draft | `Ctrl+W` |
| Discard the draft | `Ctrl+Shift+D` |
| Attach a file | `Ctrl+Shift+A` |
| Show Cc, show Bcc | `Ctrl+Shift+C`, `Ctrl+Shift+B` |
| Bold, italic, underline | `Ctrl+B`, `Ctrl+I`, `Ctrl+U` |
| Link | `Ctrl+K` |
| Bulleted list | `Ctrl+Shift+L`, `Ctrl+Shift+8` |
| Numbered list | `Ctrl+Shift+7` |
| Quote | `Ctrl+Shift+9` |
| Clear formatting | `Ctrl+\` |
| Paste without formatting | `Ctrl+Shift+V` |
| Undo, redo | `Ctrl+Z`; `Ctrl+Shift+Z`, `Ctrl+Y` |
| Command palette | `Ctrl+Shift+P` |
| Encrypt on or off | `Ctrl+Shift+Y` |

A message in its own window closes with `Ctrl+W` or `Esc`.

**In the calendar**, beside the keys above

| Action | Keys |
| --- | --- |
| Half an hour, a day | `Up`, `Down`; `Left`, `Right` |
| The ends of the working day, a screen | `Home`, `End`; `Page Up`, `Page Down` |
| New event that begins with what you type | any letter or digit |
| Look at the event; on a free time, a new one | `Enter` |
| Drop an event that you move, put it back | `Enter`, `Esc` |
| Show or hide a calendar in the list | `Space` |
| Today, as in the new Outlook | `Alt+Shift+Home` |

**In the contacts**, beside the keys above

| Action | Keys |
| --- | --- |
| Go to a name | its first letter |
| To the person, back to the list | `Enter`, `Esc` |

`Ctrl+N` makes what is on screen: a mail, an event or a contact.

### On a Mac, and on Windows

On a Mac, ⌘ is `Ctrl` and ⇧ is `Shift`, except for these. The menu bar shows them too.

| Action | Mac |
| --- | --- |
| Archive | ⌃E |
| Delete, delete permanently | ⌫, ⇧⌫ |
| Move to… | ⇧⌘M |
| New folder | ⇧⌘N |
| Snooze… | ⇧⌘H |
| Flag | ⇧⌘L |
| Mark as read, mark as unread | ⌘T, ⇧⌘T |
| Forward | ⌘J |
| Search | ⌥⌘F |
| Next message, previous message | ⌃], ⌃[ |
| Focused or Other | ⌃⇥ |
| Folder list | ⌃⌘S |
| Sync now | ⌃⌘K |
| Select or leave out this one | ⌘↩ |
| Paste without formatting | ⌥⇧⌘V |
| Today (in the calendar) | ⌘T |
| Go to a date | ⇧⌘T |
| New meeting | ⌥⌘N |
| Earlier, later | ⌥⌘←, ⌥⌘→ |
| A week back, on | ⌥⌘↑, ⌥⌘↓ |
| Day, Work week, Week, Month, Agenda | ⌥⌘1 to ⌥⌘5 |
| Move an event | ⌃⌥ and the arrows |
| Quit | ⌘Q |

There is no key for discarding a draft on a Mac, because ⇧⌘D sends in Apple Mail. New Event and New Contact are in the File menu.

Windows adds `Alt+F4` (close), `Alt+Space` (the window's menu) and `Win+Z` (snap layouts).

## Privacy

There is no server of ours. Asya Mail sends no statistics and no crash reports, and has no ads. It is free, all of it and for good.

**What goes over the network**

| To | What | When |
| --- | --- | --- |
| Your providers | Your sign-in, and everything about your mail, calendar, contacts, rules and automatic replies | Always |
| The domain of an address | The question where its mail, calendar and contacts are. Not your address, no password. | When you add an account |
| The server of a picture | A request for the picture. That server sees your internet address and the time. | Only when you allowed it |
| Thunderbird's public list | The name of your mail's domain | Only when you press **Ask** |
| A mail server of somebody else, keys.openpgp.org | The address whose key you look for | Only when you press **Look** |
| keys.openpgp.org | Your public key and address | Only when you put your key there |
| Whoever issued a certificate | The question whether it was withdrawn | Only when you press **Look it up** |
| GitHub | The question for the newest version | Only when you press **Check for a new version** |

Each of them sees your internet address, as every server does. A link you click opens in your browser, not in Asya Mail.

**What Asya Mail never does**

- It never calls home, and nobody counts who uses it.
- It never runs what is in a message, never loads a picture by itself and never opens a file by itself.
- It never sends a password over a connection that isn't encrypted.
- It never saves people, makes rules or encrypts for somebody new without being asked.
- It never installs a new version by itself.

**What is on this computer**

On Linux:

| What | Where | In the Flatpak, under `~/.var/app/io.github.dogusp.asya-mail/` |
| --- | --- | --- |
| Mail, calendar, contacts, drafts, signatures, recent searches, words you added | `~/.local/share/asya-mail/` | `data/asya-mail/` |
| Settings | `~/.config/asya-mail/` | `config/asya-mail/` |
| Attachments you opened, for at most a day or until the next start | `~/.cache/asya-mail/` | `cache/asya-mail/` |
| Whether Asya Mail ended well, and which drafts were open | `~/.local/state/asya-mail/` | `.local/state/asya-mail/` |
| Your sign-ins and passwords | your keyring | your keyring |

On Windows and macOS:

| What | Windows | macOS |
| --- | --- | --- |
| All of the above but the next two | `%LOCALAPPDATA%\asya-mail` | `~/Library/Application Support/asya-mail` |
| Attachments you opened | `%LOCALAPPDATA%\asya-mail\cache` | `~/Library/Caches/asya-mail` |
| Your sign-ins and passwords | Credential Manager | your login keychain |

The mail on this computer is **not encrypted** by Asya Mail. Other users of the computer cannot read it, but an administrator can, and so can somebody who
takes the disk. If that matters to you, encrypt your disk. The text of encrypted messages is not kept readable, unless you switched on
[finding them by their text](#on-this-computer).

**What a message can do.** Very little. Asya Mail cleans every message before it shows it. Scripts never run. Nothing is loaded and no file is opened by
itself.

## Removing Asya Mail

**You have version 1.2.2 or older?** It was called `my-mail` on your computer, and nothing of it is taken over: see [below](#coming-from-122-or-older).

What is on the server stays there in any case. **First save the backup of your keys** if you have encrypted mail, and send what waits in the Outbox.

**Linux.** Removing the package leaves your mail, settings and sign-ins on the computer. They are there again when you install Asya Mail again.

If nothing is to stay:

1. In Asya Mail, remove your accounts (Settings → Accounts). This takes their mail and sign-ins with them.
2. Close Asya Mail and remove the package, in your software app or in a terminal:

   | Package | Command |
   | --- | --- |
   | `.deb` | `sudo apt remove asya-mail` |
   | `.rpm` | `sudo dnf remove asya-mail` |
   | Flatpak | `flatpak uninstall --delete-data io.github.dogusp.asya-mail` |
   | AppImage | It is one file: delete it. |

3. Delete the folders in the table [above](#privacy). The Flatpak's last command did that already.

**Windows.** Close Asya Mail, then Settings → Apps → Installed apps → Asya Mail → Uninstall. It asks "Remove your mail from this computer too?".

- **No** (chosen at first): everything is there again when you install Asya Mail again.
- **Yes** deletes the copy of your mail, your settings and the saved sign-ins, also drafts and mail that have not reached the server yet. It also
  deletes your keys for encrypted mail. Without a backup of them, that mail can't be read again.

**macOS.** Drag Asya Mail from Applications to the Trash. Your mail, settings and sign-ins stay. If nothing is to stay, remove your accounts in Asya Mail
first, and afterwards delete the two folders in the table [above](#privacy).

### Coming from 1.2.2 or older

Up to 1.2.2 the program, its folders and its sign-ins were called `my-mail` on your computer. Newer versions are called `asya-mail` there too and don't look
at the old ones. So remove the old version first, then install the new one and add your accounts again. Your mail comes back from the server.

1. In the old version, wait until the Outbox is empty and no draft says "On this computer". Save the backup of your keys if you have encrypted mail.
2. Remove your accounts (Settings → Accounts) and close it.
3. Remove the package: `sudo apt remove asya-mail` or `sudo dnf remove asya-mail`, or
   `flatpak uninstall --delete-data io.github.dogusp.my-mail`. On Windows uninstall it under Installed apps and answer "Yes". On a Mac drag it to the Trash.
4. What is left are its folders, which you can delete: `my-mail` in `~/.local/share`, `~/.config`, `~/.local/state` and `~/.cache` on Linux, in
   `~/Library/Application Support` and `~/Library/Caches` on a Mac, in `%LOCALAPPDATA%` on Windows.

Signatures, settings and words you added to the dictionary are gone with it. Copy the signatures out before.

## When something fails

| What you see | What to do |
| --- | --- |
| "Offline" | Nothing. Your changes are kept and go out when you are connected again. |
| "… needs you to sign in again", "… needs a new password" | Press **Sign in** or **Enter password**. This happens after a new password at your provider, for example. |
| "Your system's keyring is locked…" over the list, "Unlock your system's keyring to update your mail" at the foot of the window | Press **Unlock…** over the list and answer your system's own window. You can read what is on this computer meanwhile, and your changes are kept. |
| "No keyring is running on this computer…" over the list (Linux) | Start GNOME Keyring, KWallet or KeePassXC, then press **Try again** over the list. |
| "Asya Mail needs a keyring" | Start GNOME Keyring, KWallet or KeePassXC, then press **Try again**. |
| "Microsoft is slow to answer" | Wait. Asya Mail tries again by itself. |
| "Couldn't open your browser" | Copy the link and open it in a browser on this computer. |
| "The Gmail API is still off" | Press **Open the page**, press Enable there, wait a minute, then **Try again**. |
| "… leads into the network you are in" | You may be in a café or a hotel whose network answers in your provider's place. Asya Mail sent no password. It goes on by itself in another network. |
| "Couldn't load this message" | Press **Try again**. **Details** has the technical words. |
| "Asya Mail shows formatted messages only inside a sandbox, and this system doesn't allow one" | On Ubuntu with the AppImage: take the `.deb` or the Flatpak. |
| "This message can't be read here" | It was encrypted for a key that isn't on this computer. Bring the key in from its backup. |
| "Encryption doesn't work on this computer" | Other mail works as always, and nothing is sent readable instead. Settings → Encryption → **Details** has the reason. |
| "Couldn't save mail on this computer: the disk may be full" | Make room. Settings → Mail → **Free up space** removes texts and files that the server also has. |
| A message stays in the Outbox | Open it. It says why, and what you can do. |
| Asya Mail stopped by itself | Start it again. Drafts that were open come back. |

**Reporting a problem.** Settings → About → **Copy details** copies the version, the desktop and the last crash; nothing about your mail. Then press
**Open** beside "Report a problem". Reports are public: do not write names, addresses or texts from your mail in them.

## What Asya Mail does not do

- Tasks, notes and Outlook's journal.
- Shared mailboxes.
- Printing.
- Forwarding rules.
- A list of your company's meeting rooms.
- Files in meetings at Google and on calendar servers.
- Encrypted mails about meetings, smart cards and security keys.
- Mail, reminders and snoozed messages while Asya Mail is closed.
- Any language but English.
