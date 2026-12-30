import QtQuick
import AsyaMail

// The account whose folders, calendars or contacts are shown alone, over them (DESIGN §3.49): its name, and its address below. "Sign in again"
// stands under them while it is needed.
Column {
    id: head

    property string name
    // Empty when that is its name already.
    property string address
    property bool needsSignIn: false
    property string signInWord: "Sign in again"
    // The keys are on it: its link is a Tab stop then.
    property bool cursor: false

    signal signInRequested()

    topPadding: Theme.space4
    bottomPadding: Theme.space8
    leftPadding: Theme.space10
    rightPadding: Theme.space10

    readonly property real room: Math.max(0, width - leftPadding - rightPadding)

    AnyScriptLabel {
        objectName: "headName"
        width: head.room
        horizontalAlignment: Text.AlignLeft
        textStyle: Label.Base
        weight: Theme.weightSemiBold
        tone: Label.Normal
        text: head.name
        elide: Text.ElideRight
        maximumLineCount: 1
        // The row says it.
        Accessible.ignored: true
    }
    Label {
        objectName: "headAddress"
        visible: text.length > 0
        width: head.room
        textStyle: Label.Note
        tone: Label.Muted
        text: head.address
        elide: Text.ElideRight
        Accessible.ignored: true
    }
    Row {
        visible: head.needsSignIn
        topPadding: Theme.space4
        spacing: Theme.space6

        Icon {
            anchors.verticalCenter: link.verticalCenter
            glyph: "warning"
            size: Theme.iconRow
            color: Theme.warning
        }
        LinkButton {
            id: link

            objectName: "headSignIn"
            small: true
            strong: true
            text: head.signInWord
            focusPolicy: head.cursor ? Qt.TabFocus : Qt.NoFocus
            onClicked: head.signInRequested()
            Accessible.ignored: !head.needsSignIn
        }
    }
}
