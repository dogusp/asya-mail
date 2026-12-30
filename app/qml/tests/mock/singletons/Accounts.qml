pragma Singleton

import QtQml
import AsyaMail
import ".." as Core

// The stand-in `Accounts` (../Accounts.qml) as the `AsyaMail` singleton Main.qml uses in the QML
// tests; its removal toasts go to the stand-in `Toasts` singleton.
Core.Accounts {
    toasts: Toasts
}
