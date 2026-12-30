import QtQuick

// Something of the window that most starts of Asya Mail end without (ARCHITECTURE §9): it is built when it is wanted first, and
// stays then. Until then `item` is null.
Loader {
    // A dialog that opens by itself is wanted as soon as its state asks for it; it looks at that itself once it is there.
    property bool wanted: false

    function built(): QtObject {
        active = true
        return item
    }

    active: false
    onWantedChanged: if (wanted) active = true
    Component.onCompleted: if (wanted) active = true
}
