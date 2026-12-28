import QtQml.Models

// A stand-in for the core's `ShownAccounts` in the QML tests: none at first, as with one account; `fill` has the board's three.
ListModel {
    id: model

    readonly property bool shown: count > 0
    property var calls: []
    // The rows whose folders could take what is dragged.
    property var takers: []

    signal rowsMoved()
    signal announcement(string text)

    function record(call: string) {
        calls = calls.concat([call])
    }

    function one(id: string, letter: string, changes: var): var {
        return Object.assign({
            kind: id.length > 0 ? "account" : "all", accountId: id, letter: letter, badge: "", needsSignIn: false, current: false, hint: "", spokenName: ""
        }, changes)
    }
    function fill() {
        clear()
        append([
            one("", "All", { current: true, hint: "All accounts", spokenName: "All accounts, 8 unread" }),
            one("work", "W", { badge: "5", hint: "Work, alex@example.com, 5 unread", spokenName: "Work, alex@example.com, 5 unread" }),
            one("home", "P", { badge: "3", hint: "Personal, alex@example.org, 3 unread", spokenName: "Personal, alex@example.org, 3 unread" }),
            one("studio", "S", { hint: "Studio, studio@example.net", spokenName: "Studio, studio@example.net" })
        ])
        calls = []
        rowsMoved()
    }
    function choose(row: int) {
        record("choose " + row)
        for (let at = 0; at < count; ++at)
            setProperty(at, "current", at === row)
    }
    function rowOf(accountId: string): int {
        for (let at = 0; at < count; ++at) {
            if (get(at).accountId === accountId)
                return at
        }
        return -1
    }
    function moveAccount(from: int, to: int) {
        record("moveAccount " + from + " " + to)
        if (from < 1 || to < 1 || from >= count || to >= count || from === to)
            return
        move(from, to, 1)
        rowsMoved()
        announcement("Moved to position " + to)
    }
    function canOpenFor(row: int): bool {
        return takers.includes(row)
    }
    function openFor(row: int) {
        record("openFor " + row)
    }
}
