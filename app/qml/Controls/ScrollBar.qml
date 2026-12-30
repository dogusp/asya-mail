import QtQuick
import QtQuick.Templates as T
import AsyaMail

// The scroll bar: a thin round handle, 3 px, at the outer edge of a 10 px strip over the content's edge. Under the pointer it grows
// to 6 px, away from the edge, so that it is easy to take.
// It shows while the content scrolls or the pointer is over it, and fades 0.8 s later; `lasting` keeps
// it, where nothing else tells that there is more below. The handle
// never gets shorter than 32 px, so it can be grabbed in a list of 100 000 rows; pressing the
// strip jumps there. Keys scroll the content itself, so it is not a Tab stop.
T.ScrollBar {
    id: control

    implicitWidth: Math.max(implicitBackgroundWidth + leftInset + rightInset,
                            implicitContentWidth + leftPadding + rightPadding)
    implicitHeight: Math.max(implicitBackgroundHeight + topInset + bottomInset,
                             implicitContentHeight + topPadding + bottomPadding)

    readonly property real length: horizontal ? availableWidth : availableHeight
    property bool lasting: false
    readonly property bool held: hovered || pressed
    property real thickness: held ? Theme.scrollBarHandleWide : Theme.scrollBarHandle
    readonly property bool wanted: size < 1 && (lasting || active || held)

    padding: Theme.space2
    leftPadding: vertical ? Theme.scrollBarWidth - Theme.scrollBarEdge - thickness : padding
    rightPadding: vertical ? Theme.scrollBarEdge : padding
    topPadding: horizontal ? Theme.scrollBarWidth - Theme.scrollBarEdge - thickness : padding
    bottomPadding: horizontal ? Theme.scrollBarEdge : padding
    minimumSize: length > 0 ? Math.min(1, Theme.scrollBarMinHandle / length) : 0
    visible: policy !== T.ScrollBar.AlwaysOff && size < 1
    hoverEnabled: true

    Behavior on thickness {
        NumberAnimation { duration: Theme.reduceMotion ? 0 : Theme.durationFast; easing.type: Theme.easeOut }
    }

    contentItem: Rectangle {
        objectName: "scrollHandle"
        implicitWidth: control.thickness
        implicitHeight: control.thickness
        radius: control.thickness / 2
        color: control.held ? Theme.muted : Theme.scrollHandle
        opacity: 0

        states: State {
            name: "shown"
            when: control.wanted

            PropertyChanges {
                control.contentItem.opacity: 1
            }
        }

        transitions: [
            Transition {
                from: "shown"

                SequentialAnimation {
                    PauseAnimation { duration: Theme.scrollBarHideDelay }
                    NumberAnimation { property: "opacity"; duration: Theme.fadeNormal; easing.type: Theme.easeOut }
                }
            }
        ]
    }

    background: Item {
        implicitWidth: Theme.scrollBarWidth
        implicitHeight: Theme.scrollBarWidth
    }

    Accessible.role: Accessible.ScrollBar
    Accessible.name: "Scroll bar"
}
