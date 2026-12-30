pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Templates as T
import AsyaMail

// The strip of accounts at the far left (DESIGN §3.49): all of them, each one alone, and the plus. What is chosen here goes for the folders, the
// calendar and the contacts. It is there from the second account on; the core's `ShownAccounts` has its rows.
//
// Keys (§4.1): the strip is one Tab stop. Up/Down, Home/End move; Enter or Space chooses; Alt+Up and Alt+Down move an account among the
// others; Menu or Shift+F10 opens its menu.
FocusScope {
    id: strip

    required property var accounts

    readonly property bool windowActive: Window.active
    // The place the keys are on: a row of the accounts, or the plus after them.
    property int at: 0
    // Whose place that is, so that the keys go with it when it moves.
    property string held
    property bool onPlus: false
    // Where messages are dragged to, -1 for nowhere.
    property int dropRow: -1
    // The account that is dragged and where it would land.
    property int moveFrom: -1
    property int moveTo: -1

    readonly property Item place: at < rows.count ? (rows.itemAt(at) as Entry)?.tile ?? null : plus
    readonly property alias contentHeight: scroll.contentHeight

    // Something was chosen, with the keyboard or not.
    signal chosen(bool byKeyboard)
    signal addRequested()
    signal menuRequested(string accountId, Item item, var at, bool byKeyboard)

    component Entry: Item {
        id: entry

        required property int index
        required property string kind
        required property string accountId
        required property string letter
        required property string badge
        required property bool needsSignIn
        required property bool current
        required property string hint
        required property string spokenName
        readonly property bool all: kind === "all"
        readonly property alias tile: spot

        width: spot.width
        // The line under "All" belongs to it.
        height: spot.height + (all ? line.height + Theme.space8 : 0)

        AccountTile {
            id: spot

            objectName: entry.all ? "accountTileAll" : "accountTile"
            letter: entry.all ? "" : entry.letter
            word: entry.all ? entry.letter : ""
            badge: entry.badge
            needsSignIn: entry.needsSignIn
            current: entry.current
            windowActive: strip.windowActive
            hint: entry.hint
            spokenName: entry.spokenName
            cursor: strip.at === entry.index
            focusShown: control.visualFocus
            dropMarked: strip.dropRow === entry.index
            movable: !entry.all
            onPressed: {
                strip.go(entry.index)
                // A click never shows the ring.
                strip.focusStrip(Qt.MouseFocusReason)
                strip.choose(false)
            }
            onMenuRequested: (point) => {
                strip.go(entry.index)
                if (!entry.all)
                    strip.menuRequested(entry.accountId, spot, point, false)
            }
            onMoveStarted: {
                strip.moveFrom = entry.index
                strip.moveTo = entry.index
            }
            onMovedBy: (distance) => strip.moveTo = Math.max(1, strip.rowNear(entry.y + spot.height / 2 + distance))
            onMoveFinished: {
                const [from, to] = [strip.moveFrom, strip.moveTo]
                strip.moveFrom = -1
                strip.moveTo = -1
                strip.go(from)
                strip.accounts.moveAccount(from, to)
            }
        }
        Rectangle {
            id: line

            objectName: "accountLine"
            visible: entry.all
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.bottom: parent.bottom
            width: Theme.accountLine
            height: Theme.borderWidth
            color: Theme.border
        }
    }

    function focusStrip(reason: int) {
        control.forceActiveFocus(reason)
        // It keeps its old reason when it has the focus already.
        control.focusReason = reason
    }

    // The keys stand on this place now.
    function go(row: int) {
        at = Math.max(0, Math.min(rows.count, row))
        onPlus = at === rows.count
        held = (rows.itemAt(at) as Entry)?.accountId ?? ""
        const item = place
        if (!item)
            return
        const top = item.mapToItem(places, 0, 0).y
        const room = Theme.space12
        if (top - room < scroll.contentY)
            scroll.contentY = Math.max(0, top - room)
        else if (top + item.height + room > scroll.contentY + scroll.height)
            scroll.contentY = Math.min(scroll.contentHeight - scroll.height, top + item.height + room - scroll.height)
    }

    function choose(byKeyboard: bool) {
        if (at === rows.count) {
            addRequested()
            return
        }
        accounts.choose(at)
        chosen(byKeyboard)
    }

    // The row whose tile is nearest to this height among them.
    function rowNear(y: real): int {
        let found = 0
        for (let row = 0; row < rows.count; ++row) {
            const item = rows.itemAt(row)
            if (item && y >= item.y - places.spacing / 2)
                found = row
        }
        return found
    }

    // The row under a point of the strip, -1 for none: where messages are.
    function rowAt(point: point): int {
        for (let row = 0; row < rows.count; ++row) {
            const tile = (rows.itemAt(row) as Entry)?.tile ?? null
            if (tile && tile.contains(tile.mapFromItem(strip, point.x, point.y)))
                return row
        }
        return -1
    }

    function chosenRow(): int {
        for (let row = 0; row < rows.count; ++row) {
            if ((rows.itemAt(row) as Entry)?.current)
                return row
        }
        return 0
    }

    // The rows came, went or changed places: the keys stay with the account they were on.
    function keepPlace() {
        if (onPlus) {
            go(rows.count)
            return
        }
        const row = held.length > 0 ? accounts.rowOf(held) : 0
        go(row >= 0 ? row : Math.min(at, rows.count - 1))
    }

    onDropRowChanged: if (dropRow >= 0) accounts.openFor(dropRow)

    Connections {
        target: strip.accounts

        function onRowsMoved() {
            Qt.callLater(strip.keepPlace)
        }
        function onAnnouncement(text: string) {
            if (strip.activeFocus)
                strip.Accessible.announce(text)
        }
    }

    Rectangle {
        anchors.fill: parent
        color: Theme.window
    }
    Rectangle {
        objectName: "stripEdge"
        anchors.right: parent.right
        width: Theme.borderWidth
        height: parent.height
        color: Theme.border
    }

    T.Control {
        id: control

        objectName: "accountStripControl"
        anchors.fill: parent
        anchors.rightMargin: Theme.borderWidth
        focusPolicy: Qt.StrongFocus
        focus: true
        padding: 0
        clip: true
        // The keys come to what is chosen, and back from a menu to where they were.
        onActiveFocusChanged: {
            if (activeFocus && [Qt.TabFocusReason, Qt.BacktabFocusReason, Qt.ShortcutFocusReason].includes(focusReason))
                strip.go(strip.chosenRow())
        }

        contentItem: Flickable {
            id: scroll

            objectName: "accountStripScroll"
            contentHeight: places.y + places.height + Theme.space8
            acceptedButtons: Qt.NoButton
            boundsBehavior: Flickable.StopAtBounds

            Column {
                id: places

                y: Theme.space12
                anchors.horizontalCenter: parent.horizontalCenter
                spacing: Theme.space8

                Repeater {
                    id: rows

                    model: strip.accounts

                    Entry {}
                }
                AccountTile {
                    id: plus

                    objectName: "accountTileAdd"
                    glyph: "plus"
                    hint: "Add an account"
                    spokenName: hint
                    windowActive: strip.windowActive
                    cursor: strip.at === rows.count
                    focusShown: control.visualFocus
                    onPressed: {
                        strip.go(rows.count)
                        strip.focusStrip(Qt.MouseFocusReason)
                        strip.choose(false)
                    }
                }
            }

            // Where a dragged account will land: a 2 px accent line between two, as in Settings.
            Rectangle {
                readonly property Item goal: strip.moveTo >= 0 ? rows.itemAt(strip.moveTo) : null

                objectName: "accountMoveLine"
                visible: goal !== null && strip.moveTo !== strip.moveFrom
                x: places.x
                width: places.width
                height: Theme.focusRingWidth
                color: Theme.accent
                y: goal === null ? 0 : places.y - height / 2 + (strip.moveTo > strip.moveFrom
                    ? goal.y + goal.height + places.spacing / 2 : goal.y - places.spacing / 2)
            }
        }

        Keys.onPressed: (event) => {
            const plain = event.modifiers === Qt.NoModifier || event.modifiers === Qt.KeypadModifier
            const alt = event.modifiers === Qt.AltModifier
            const menu = event.key === Qt.Key_Menu || event.key === Qt.Key_F10 && event.modifiers === Qt.ShiftModifier
                         || OwnKeys.opensMenu(event)
            event.accepted = true
            if (menu && strip.held.length > 0)
                strip.menuRequested(strip.held, strip.place, null, true)
            else if (alt && event.key === Qt.Key_Up)
                strip.accounts.moveAccount(strip.at, strip.at - 1)
            else if (alt && event.key === Qt.Key_Down)
                strip.accounts.moveAccount(strip.at, strip.at + 1)
            else if (plain && event.key === Qt.Key_Up)
                strip.go(strip.at - 1)
            else if (plain && event.key === Qt.Key_Down)
                strip.go(strip.at + 1)
            else if (plain && event.key === Qt.Key_Home)
                strip.go(0)
            else if (plain && event.key === Qt.Key_End)
                strip.go(rows.count)
            else if (plain && (event.key === Qt.Key_Return || event.key === Qt.Key_Enter || event.key === Qt.Key_Space) && !event.isAutoRepeat)
                strip.choose(true)
            else
                event.accepted = menu
        }
        // On an account these keys move it (§4.1), whatever they do elsewhere.
        Keys.onShortcutOverride: (event) => event.accepted = event.modifiers === Qt.AltModifier
            && (event.key === Qt.Key_Up || event.key === Qt.Key_Down)
    }

    Accessible.role: Accessible.ToolBar
    Accessible.name: "Accounts"
}
