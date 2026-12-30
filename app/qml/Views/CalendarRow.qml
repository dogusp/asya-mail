pragma ComponentBehavior: Bound

import QtQuick
import AsyaMail

// A row of the calendars in the left pane (DESIGN §3.27): an account with its chevron, or a calendar with its check box, its sign and
// a lock when it can only be read. A calendar that is hidden is `muted`.
Item {
    id: row

    required property int index
    required property string kind
    required property string name
    required property string provider
    required property string shape
    required property string colour
    required property bool shown
    required property bool readOnly
    required property bool expandable
    required property bool expanded
    required property bool needsSignIn
    // Its deleting or its new name hasn't reached the server.
    required property bool waits
    // The server didn't take that.
    required property bool failed
    // Why it can't be read any more; empty while it can.
    required property string closed
    required property string spokenName

    property bool cursor: false
    property bool focusShown: false
    // Its name is being typed.
    property bool naming: false
    property string nameText
    property string nameProblem
    // It would take the event being dragged.
    property bool dropMarked: false
    readonly property ActionsRename rename: field.item as ActionsRename

    signal pressed()
    signal menuRequested(var point)
    signal signInRequested()
    signal named(string name)
    signal namingCancelled()

    readonly property bool account: kind === "account"
    // The account whose calendars are shown alone.
    readonly property bool head: kind === "head"
    readonly property bool listed: !account && !head
    readonly property real gapAbove: account && index > 0 ? Theme.accountGap : 0
    readonly property alias body: rowBody

    implicitHeight: gapAbove + rowBody.height + (rename ? Math.max(0, rename.implicitHeight - Theme.calendarRow) : 0)

    Item {
        id: rowBody

        objectName: "calendarRowBody"
        y: row.gapAbove
        width: parent.width
        height: row.head ? accountHead.implicitHeight : Theme.calendarRow

        Rectangle {
            anchors.fill: parent
            radius: Theme.radiusControl
            visible: hover.hovered && !row.head
            color: press.pressed ? Theme.press : Theme.hover
        }
        AccountHead {
            id: accountHead

            objectName: "calendarHead"
            visible: row.head
            width: parent.width
            name: row.head ? row.name : ""
            address: row.head ? row.provider : ""
            needsSignIn: row.head && row.needsSignIn
            cursor: row.cursor
            onSignInRequested: row.signInRequested()
        }
        ActionsDropMark {
            anchors.fill: parent
            visible: row.dropMarked
        }

        Icon {
            id: chevron

            objectName: "calendarChevron"
            x: Theme.space10
            anchors.verticalCenter: parent.verticalCenter
            glyph: !row.account ? "" : row.expanded ? "chevron-down" : "chevron-right"
            size: Theme.iconSm
            color: Theme.text
        }
        Icon {
            id: warning

            objectName: "calendarRowWarning"
            x: chevron.x + Theme.iconSm + Theme.space10
            anchors.verticalCenter: parent.verticalCenter
            glyph: row.needsSignIn && !row.head ? "warning" : ""
            size: Theme.iconRow
            color: Theme.warning
        }
        CheckMark {
            id: box

            objectName: "calendarCheck"
            visible: row.listed
            x: Theme.space10
            anchors.verticalCenter: parent.verticalCenter
            value: row.shown ? CheckMark.On : CheckMark.Off
        }
        CalendarMark {
            id: sign

            objectName: "calendarRowSign"
            visible: row.listed
            x: box.x + box.width + Theme.space8
            anchors.verticalCenter: parent.verticalCenter
            shape: row.shape
            colour: row.colour
        }

        AnyScriptLabel {
            id: nameLabel

            objectName: "calendarName"
            visible: !row.naming && !row.head
            x: !row.account ? sign.x + sign.width + Theme.space8
             : row.needsSignIn ? warning.x + warning.width + Theme.space10 : warning.x
            width: Math.max(0, trailing.x - x - (trailing.width > 0 ? Theme.space10 : 0))
            anchors.verticalCenter: parent.verticalCenter
            horizontalAlignment: Text.AlignLeft
            textStyle: Label.Base
            weight: row.account ? Theme.weightSemiBold : Theme.weightRegular
            tone: row.account ? Label.Normal : row.shown && !row.waits ? Label.Soft : Label.Muted
            text: row.name
            elide: Text.ElideRight
            maximumLineCount: 1
            Accessible.ignored: true
        }

        Row {
            id: trailing

            visible: !row.head
            anchors.right: parent.right
            anchors.rightMargin: Theme.space10
            anchors.verticalCenter: parent.verticalCenter
            spacing: Theme.space6

            Text {
                objectName: "calendarProvider"
                visible: text.length > 0
                text: row.needsSignIn ? "" : row.provider
                textFormat: Text.PlainText
                font.family: Theme.fontFamily
                font.pixelSize: Theme.textXs
                color: Theme.muted
                Accessible.ignored: true
            }
            LinkButton {
                objectName: "calendarSignIn"
                visible: row.needsSignIn
                small: true
                strong: true
                text: "Sign in again"
                // A Tab stop only while the keys are on its row, so the list stays one stop.
                focusPolicy: row.cursor ? Qt.TabFocus : Qt.NoFocus
                onClicked: row.signInRequested()
                Accessible.ignored: !row.needsSignIn
            }
            Icon {
                objectName: "calendarWaits"
                anchors.verticalCenter: parent.verticalCenter
                glyph: row.waits ? "offline" : ""
                size: Theme.iconSm
                color: Theme.muted
            }
            Icon {
                objectName: "calendarFailed"
                anchors.verticalCenter: parent.verticalCenter
                glyph: row.failed ? "error" : ""
                size: Theme.iconSm
                color: Theme.negative
            }
            Icon {
                objectName: "calendarClosed"
                anchors.verticalCenter: parent.verticalCenter
                glyph: row.closed.length > 0 ? "warning" : ""
                size: Theme.iconSm
                color: Theme.warning
            }
            Icon {
                objectName: "calendarLock"
                anchors.verticalCenter: parent.verticalCenter
                glyph: row.readOnly ? "lock" : ""
                size: Theme.iconSm
                color: Theme.muted
            }
        }

        Loader {
            id: field

            width: parent.width
            active: row.naming
            sourceComponent: ActionsRename {
                fieldName: "Calendar name"
                fieldHeight: Theme.calendarRow
                initialText: row.nameText
                problem: row.nameProblem
                nameStart: nameLabel.x
                onAccepted: (name) => row.named(name)
                onCancelled: row.namingCancelled()
                Component.onCompleted: start()
            }
        }

        ToolTip {
            objectName: "calendarClosedTip"
            text: row.closed
            visible: row.closed.length > 0 && (hover.hovered || row.focusShown)
        }
        FocusRing {
            shown: row.focusShown && !row.naming
            inside: true
        }
        HoverHandler {
            id: hover
        }
        TapHandler {
            id: press

            onTapped: if (!row.head) row.pressed()
        }
        TapHandler {
            acceptedButtons: Qt.RightButton
            onTapped: (eventPoint) => row.menuRequested(eventPoint.position)
        }
    }

    Accessible.role: Accessible.TreeItem
    Accessible.name: spokenName
    Accessible.checkable: listed
    Accessible.checked: listed && shown
    Accessible.expandable: account && expandable
    Accessible.expanded: account && expanded
    Accessible.focusable: true
    Accessible.focused: cursor && focusShown
    Accessible.onPressAction: if (!head) pressed()
    Accessible.onToggleAction: if (!head) pressed()
}
