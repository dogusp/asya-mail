pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Templates as T
import AsyaMail

// Everything the actions open over the main window (DESIGN §3.4, §3.12–§3.14), in one place: the menus,
// the pickers, the palette, the shortcut sheet, the two questions and the label of a drag. The main
// window makes one, over its panes, and tells it where the toolbar's buttons are; the core's
// commands do the rest (`Commands.requested`), whether a key, a menu, a button or the palette ran
// them.
Item {
    id: host

    required property var commands
    required property var actions
    required property var folderPicker
    required property var categoryPicker
    required property var timeChoices
    required property var meetingProposal
    required property var commandPalette
    required property var shortcuts
    required property var messageSource
    // function(command): Item, the toolbar's button for a command, or null when it is not shown.
    required property var anchorFor
    // function(point in this item): int, the folder pane's row under it, -1 for none.
    required property var folderAt
    // The same for the strip of accounts.
    property var accountAt: (point) => -1
    // Rows of the folder pane that are to show that a drop is taken: -1 for none.
    readonly property alias dropRow: drag.targetRow

    readonly property alias drag: drag
    // Several windows have one of these: the one in front answers the commands.
    property bool listening: true
    // What was opened once, `null` before.
    readonly property PickersFolder folders: foldersLater.item as PickersFolder
    readonly property PickersCategories categories: categoriesLater.item as PickersCategories
    readonly property PickersTimes times: timesLater.item as PickersTimes
    readonly property PickersProposal proposal: proposalLater.item as PickersProposal
    // One of the panels has the keys: the window's own shortcuts wait.
    readonly property bool capturing: [messageMenu, folderMenu, accountMenu, moreMenu, programMenu, folders, categories, times, proposal,
                                       managementLater.item as PickersManage, panelLater.item as PalettePanel,
                                       sheetLater.item as PaletteShortcuts, sourceLater.item as ActionsSource,
                                       questionLater.item as ConfirmDialog].some(panel => panel?.engaged ?? false)
    // What the open menu or panel belongs to; null for one that belongs to nothing on screen.
    readonly property var over: [messageMenu, folderMenu, accountMenu, moreMenu, programMenu, folders, categories, times, proposal]
        .find(panel => panel?.engaged ?? false) ?? null
    readonly property Item anchor: over !== null && over === times ? times.anchorItem : over?.parent ?? null
    // It was opened there with the pointer, whatever had the keyboard; with the keyboard it belongs to what had that.
    readonly property bool pointed: over !== null && !over.openedFromKeyboard
    // A command that came from the pointer moves the focus without showing it.
    property bool fromKeyboard: true

    // The menu of the selected messages, at a point of `item` (right-click) or under it (the keys).
    function openMessageMenu(item: Item, at: var, byKeyboard: bool) {
        messageMenu.show(actions.messageEntries(), item, at, byKeyboard, false)
    }

    // The toolbar's More menu.
    function openMoreMenu(button: Item, byKeyboard: bool) {
        moreMenu.show(actions.moreEntries(), button, null, byKeyboard, true)
    }

    // The main menu under its button, their right edges in line; asked for again, it closes.
    readonly property bool mainMenuOpen: programMenu.engaged
    readonly property alias mainMenu: programMenu

    function toggleMainMenu(button: Item, byKeyboard: bool) {
        if (programMenu.engaged) {
            programMenu.close()
            return
        }
        // Where the search covers the header the button is not there: the menu opens under the header then.
        const item = button.visible ? button : button.parent
        const at = button.visible ? Qt.point(item.width, item.height + Theme.space4)
                                  : Qt.point(item.width - Theme.space6, item.height)
        programMenu.show(actions.mainEntries(), item, at, byKeyboard, true)
    }

    // A folder's menu; `row` is its row in `Folders`.
    function openFolderMenu(row: int, item: Item, at: var, byKeyboard: bool) {
        folderMenu.row = row
        folderMenu.show(actions.folderEntries(row), item, at, byKeyboard, false)
    }

    // An account's menu in the strip.
    function openAccountMenu(accountId: string, item: Item, at: var, byKeyboard: bool) {
        accountMenu.accountId = accountId
        accountMenu.show(actions.accountEntries(accountId), item, at, byKeyboard, false)
    }

    // A right-click on the toolbar's flag: the dates.
    function openFlagDates(button: Item, byKeyboard: bool) {
        (timesLater.built() as PickersTimes).show("flag", button, byKeyboard)
    }

    // "Change" beside the time a message comes back.
    function openSnoozeTimes(button: Item, byKeyboard: bool) {
        (timesLater.built() as PickersTimes).show("snooze", button, byKeyboard)
    }

    // "Propose a new time" of the invitation in this row of `reading`, which opens it once the core has
    // the meeting (`propose-time`); without a button it is the palette's.
    property Item proposalAnchor: null
    property bool proposalFromKeyboard: true

    function openProposal(reading: var, row: int, button: Item, byKeyboard: bool) {
        proposalAnchor = button
        proposalFromKeyboard = byKeyboard
        reading.proposeTime(row)
    }

    function runFrom(command: string, byKeyboard: bool) {
        fromKeyboard = byKeyboard
        commands.run(command)
        fromKeyboard = true
    }

    Connections {
        target: host.commands
        enabled: host.listening

        function onRequested(command: string) {
            const anchor = host.anchorFor(command)
            const byKeyboard = host.fromKeyboard
            switch (command) {
            case "move": (foldersLater.built() as PickersFolder).show("move", anchor, byKeyboard); break
            // In the place of moving, for a message that is a file.
            case "copy-to-folder": (foldersLater.built() as PickersFolder).show("copy", host.anchorFor("move"), byKeyboard); break
            case "go-to-folder": (foldersLater.built() as PickersFolder).show("go-to", null, byKeyboard); break
            case "categories": (categoriesLater.built() as PickersCategories).show(anchor, byKeyboard); break
            case "manage-categories": host.manageCategories(byKeyboard); break
            case "flag-date": (timesLater.built() as PickersTimes).show("flag", anchor, byKeyboard); break
            case "snooze": (timesLater.built() as PickersTimes).show("snooze", anchor, byKeyboard); break
            case "snooze-date": (timesLater.built() as PickersTimes).showDate("snooze", anchor, byKeyboard); break
            case "propose-time":
                (proposalLater.built() as PickersProposal).show(host.proposalAnchor, host.proposalAnchor ? host.proposalFromKeyboard : byKeyboard, null)
                host.proposalAnchor = null
                break
            case "command-palette": (panelLater.built() as PalettePanel).show(); break
            case "shortcuts": (sheetLater.built() as PaletteShortcuts).show(byKeyboard); break
            case "view-source": (sourceLater.built() as ActionsSource).show(byKeyboard); break
            }
        }
    }

    Connections {
        target: host.actions
        enabled: host.listening

        // A question, or the answer to the last one gone with its folder or its messages.
        function onAskingChanged() {
            if (host.actions.asking)
                (questionLater.built() as ConfirmDialog).openFromKeyboard()
            else
                (questionLater.item as ConfirmDialog)?.close()
        }
    }

    ActionsMenu {
        id: messageMenu

        objectName: "messageMenu"
        name: host.actions.count > 1 ? "Messages" : "Message"
        leastWidth: host.actions.count > 1 ? Theme.severalMenuWidth : Theme.messageMenuWidth
        onChosen: (command) => host.runFrom(command, openedFromKeyboard)
    }

    ActionsMenu {
        id: moreMenu

        objectName: "moreMenu"
        name: "More actions"
        onChosen: (command) => host.runFrom(command, openedFromKeyboard)
    }

    ActionsMenu {
        id: programMenu

        objectName: "mainMenu"
        name: "Main menu"
        pictures: true
        leastWidth: Theme.mainMenuWidth
        closeKey: Qt.Key_F10
        // A press on its button is the button's: that closes it, instead of opening it once more.
        closePolicy: keeper.leaving ? T.Popup.NoAutoClose : T.Popup.CloseOnEscape | T.Popup.CloseOnPressOutsideParent
        onChosen: (command) => host.runFrom(command, openedFromKeyboard)
    }

    ActionsMenu {
        id: folderMenu

        property int row: -1

        objectName: "folderMenu"
        name: "Folder"
        onChosen: (command) => host.actions.runOnFolder(command, row)
    }

    ActionsMenu {
        id: accountMenu

        property string accountId

        objectName: "accountMenu"
        name: "Account"
        onChosen: (command) => host.actions.runOnAccount(command, accountId)
    }

    Later {
        id: foldersLater

        sourceComponent: Component {
            PickersFolder {
                objectName: "folderPicker"
                picker: host.folderPicker
            }
        }
    }

    Later {
        id: categoriesLater

        sourceComponent: Component {
            PickersCategories {
                objectName: "categoryPicker"
                picker: host.categoryPicker
                onManageRequested: host.manageCategories(openedFromKeyboard)
            }
        }
    }

    Later {
        id: managementLater

        sourceComponent: Component {
            PickersManage {
                objectName: "manageCategories"
                picker: host.categoryPicker
            }
        }
    }

    function manageCategories(byKeyboard: bool) {
        (managementLater.built() as PickersManage).show(byKeyboard)
    }

    Later {
        id: timesLater

        sourceComponent: Component {
            PickersTimes {
                objectName: "timePicker"
                picker: host.timeChoices
            }
        }
    }

    Later {
        id: proposalLater

        sourceComponent: Component {
            PickersProposal {
                proposal: host.meetingProposal
            }
        }
    }

    Later {
        id: panelLater

        sourceComponent: Component {
            PalettePanel {
                objectName: "commandPalette"
                commandPalette: host.commandPalette
                commands: host.commands
            }
        }
    }

    Later {
        id: sheetLater

        sourceComponent: Component {
            PaletteShortcuts {
                objectName: "shortcutSheet"
                shortcuts: host.shortcuts
            }
        }
    }

    Later {
        id: sourceLater

        sourceComponent: Component {
            ActionsSource {
                objectName: "messageSource"
                source: host.messageSource
            }
        }
    }

    Later {
        id: questionLater

        sourceComponent: Component {
            ConfirmDialog {
                objectName: "question"
                property bool answered: false

                title: host.actions.questionTitle
                message: host.actions.questionText
                actionText: host.actions.questionAction
                onAboutToShow: answered = false
                onConfirmed: {
                    answered = true
                    host.actions.answer(true)
                }
                // Cancel, Esc, or the window took it away: nothing is deleted. `confirmed` comes after it
                // has begun to close, so this waits until it has.
                onClosed: if (!answered) host.actions.answer(false)
            }
        }
    }

    ActionsDrag {
        id: drag

        objectName: "drag"
        anchors.fill: parent
        actions: host.actions
        folderAt: host.folderAt
        accountAt: host.accountAt
    }
}
