import QtQuick
import AsyaMail

// One place of the strip of accounts (DESIGN §3.49): the word "All", an account's letter with what is unread in its Inbox, or the plus. It
// only draws and says what was pressed; the strip has the keyboard.
Item {
    id: tile

    // In the circle; empty for the others.
    property string letter
    property string word
    property string glyph
    property string badge
    property bool needsSignIn: false
    property bool current: false
    property bool windowActive: true
    property string hint
    property string spokenName
    property bool cursor: false
    property bool focusShown: false
    // Messages dragged over it: its account opens.
    property bool dropMarked: false
    // It is being moved among the others.
    readonly property alias dragged: mover.active
    property bool movable: false

    signal pressed()
    signal menuRequested(var point)
    // It was dragged this far, up or down.
    signal moveStarted()
    signal movedBy(real distance)
    signal moveFinished()

    readonly property bool lit: Theme.contrast && current && windowActive
    readonly property color ink: lit ? Theme.accentOn : current || dropMarked ? Theme.text : Theme.muted

    implicitWidth: Theme.accountTile
    implicitHeight: Theme.accountTile

    SelectionFill {
        objectName: "accountSelection"
        anchors.fill: parent
        radius: Theme.accountTileRadius
        visible: tile.current || tile.dropMarked
        windowActive: tile.windowActive
        content: tile.lit
    }
    Rectangle {
        objectName: "accountOverlay"
        anchors.fill: parent
        radius: Theme.accountTileRadius
        visible: hover.hovered && !tile.current && !tile.dropMarked || mover.active
        color: press.pressed || mover.active ? Theme.press : Theme.hover
    }

    Rectangle {
        objectName: "accountCircle"
        anchors.centerIn: parent
        visible: tile.letter.length > 0
        width: Theme.accountCircle
        height: Theme.accountCircle
        radius: width / 2
        color: tile.current && !tile.lit ? Theme.pane : Theme.avatar
        border.width: Theme.contrast ? Theme.borderWidth : 0
        border.color: Theme.border

        Text {
            objectName: "accountLetter"
            anchors.centerIn: parent
            text: tile.letter
            textFormat: Text.PlainText
            font.family: Theme.fontFamily
            font.pixelSize: Theme.textMd
            font.weight: Theme.weightSemiBold
            color: Theme.text
            Accessible.ignored: true
        }
    }
    Text {
        objectName: "accountWord"
        anchors.centerIn: parent
        visible: text.length > 0
        text: tile.word
        textFormat: Text.PlainText
        font.family: Theme.fontFamily
        font.pixelSize: Theme.textBase
        font.weight: Theme.weightSemiBold
        color: tile.ink
        Accessible.ignored: true
    }
    Icon {
        anchors.centerIn: parent
        glyph: tile.glyph
        size: Theme.accountPlus
        color: tile.ink
    }

    // Its outline is the strip's ground, so that it stands clear of the letter.
    Rectangle {
        objectName: "accountBadge"
        visible: tile.badge.length > 0
        anchors.top: parent.top
        anchors.topMargin: -Theme.accountBadgeUp
        anchors.right: parent.right
        anchors.rightMargin: -Theme.accountBadgeOut
        height: Theme.accountBadge
        width: Math.max(height, count.implicitWidth + 2 * Theme.accountBadgePadding)
        radius: height / 2
        color: Theme.accentFill
        border.width: Theme.accountBadgeLine
        border.color: Theme.window

        Text {
            id: count

            objectName: "accountUnread"
            anchors.centerIn: parent
            text: tile.badge
            textFormat: Text.PlainText
            font.family: Theme.fontFamily
            font.pixelSize: Theme.accountBadgeText
            font.weight: Theme.weightSemiBold
            color: Theme.accentOn
            Accessible.ignored: true
        }
    }
    Rectangle {
        objectName: "accountWarning"
        visible: tile.needsSignIn
        anchors.top: parent.top
        anchors.topMargin: -Theme.accountBadgeUp
        anchors.right: parent.right
        anchors.rightMargin: -Theme.accountWarningOut
        width: Theme.accountBadge
        height: Theme.accountBadge
        radius: height / 2
        color: Theme.window

        Icon {
            anchors.centerIn: parent
            glyph: "warning"
            size: Theme.accountWarning
            color: Theme.warning
        }
    }

    FocusRing {
        shown: tile.cursor && tile.focusShown
        targetRadius: Theme.accountTileRadius
    }

    ToolTip {
        objectName: "accountHint"
        // Beside the strip: below it would cover the next account.
        x: tile.width + Theme.space12
        y: Math.round((tile.height - height) / 2)
        text: tile.hint
        visible: tile.hint.length > 0 && (hover.hovered || tile.cursor && tile.focusShown) && !mover.active && !tile.dropMarked
    }

    HoverHandler {
        id: hover
    }
    TapHandler {
        id: press

        onTapped: tile.pressed()
    }
    TapHandler {
        acceptedButtons: Qt.RightButton
        onTapped: (eventPoint) => tile.menuRequested(eventPoint.position)
    }
    DragHandler {
        id: mover

        objectName: "accountMover"
        target: null
        enabled: tile.movable
        xAxis.enabled: false
        onActiveChanged: {
            if (active)
                tile.moveStarted()
            else
                tile.moveFinished()
        }
        onTranslationChanged: if (active) tile.movedBy(translation.y)
    }

    Accessible.role: Accessible.Button
    Accessible.name: tile.spokenName
    Accessible.checkable: tile.glyph.length === 0
    Accessible.checked: tile.current
    Accessible.focusable: true
    Accessible.focused: tile.cursor && tile.focusShown
    Accessible.onPressAction: tile.pressed()
    Accessible.onToggleAction: tile.pressed()
}
