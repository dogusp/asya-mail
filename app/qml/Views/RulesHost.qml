pragma ComponentBehavior: Bound

import QtQuick
import AsyaMail

// Everything the rules open over the window (DESIGN §3.42): the editor, its short form, the folders to choose from,
// and the question before the first change at Microsoft. The main window has one, over Settings too.
Item {
    id: host

    required property var rules
    required property var editor
    required property var folderPicker

    // `null` until they are opened first.
    readonly property RulesEditor editorDialog: wholeLater.item as RulesEditor
    readonly property RulesLike likeDialog: likeLater.item as RulesLike
    readonly property RulesWarning warning: questionLater.item as RulesWarning
    readonly property PickersFolder folders: foldersLater.item as PickersFolder
    // One of them has the keys.
    readonly property bool engaged: (editorDialog?.engaged ?? false) || (likeDialog?.engaged ?? false)
        || (warning?.engaged ?? false) || (folders?.engaged ?? false)

    function chooseFolder(line: int, anchor: Item, fromKeyboard: bool) {
        const picker = foldersLater.built() as PickersFolder
        editor.chooseFolder(line)
        picker.show("choose", anchor, fromKeyboard)
    }

    Connections {
        target: host.editor

        function onOpened() {
            if (host.editor.page === "like") {
                (likeLater.built() as RulesLike).openFromKeyboard()
                return
            }
            const whole = wholeLater.built() as RulesEditor
            const like = host.likeDialog
            // From the short form: it goes first, and what had the keyboard before it gets it back in the end.
            const before = like?.visible ? like.returnFocusTo : null
            like?.close()
            whole.openFromKeyboard()
            if (before)
                whole.returnFocusTo = before
        }

        function onFinished() {
            host.folders?.close()
            host.editorDialog?.close()
            host.likeDialog?.close()
        }
    }

    Connections {
        target: host.rules

        function onWarningAsked() {
            (questionLater.built() as RulesWarning).openFromKeyboard()
        }
    }

    Later {
        id: wholeLater

        sourceComponent: Component {
            RulesEditor {
                objectName: "ruleEditor"
                editor: host.editor
                onFolderRequested: (line, anchor, fromKeyboard) => host.chooseFolder(line, anchor, fromKeyboard)
            }
        }
    }

    Later {
        id: likeLater

        sourceComponent: Component {
            RulesLike {
                objectName: "ruleLike"
                editor: host.editor
                onFolderRequested: (line, anchor, fromKeyboard) => host.chooseFolder(line, anchor, fromKeyboard)
            }
        }
    }

    Later {
        id: foldersLater

        sourceComponent: Component {
            PickersFolder {
                objectName: "ruleFolders"
                picker: host.folderPicker
            }
        }
    }

    Later {
        id: questionLater

        sourceComponent: Component {
            RulesWarning {
                objectName: "rulesWarning"
                onAnswered: (change) => host.rules.answer(change)
            }
        }
    }
}
