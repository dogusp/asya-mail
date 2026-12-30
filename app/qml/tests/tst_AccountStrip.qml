import QtQuick
import QtTest
import AsyaMail
import "mock" as Core

TestCase {
    id: testCase

    name: "AccountStrip"
    width: 400
    height: 500
    visible: true
    when: windowShown

    Component {
        id: hostComponent

        Item {
            property alias accounts: accounts
            property alias strip: strip

            width: 400
            height: 480

            Core.ShownAccounts { id: accounts }
            AccountStrip {
                id: strip

                width: Theme.accountStripWidth
                height: parent.height
                accounts: accounts
            }
        }
    }
    Component { id: spyComponent; SignalSpy {} }

    function cleanup() {
        Session.reset()
    }

    function make(properties) {
        const host = createTemporaryObject(hostComponent, testCase, properties ?? {})
        host.accounts.fill()
        waitForRendering(host)
        return host
    }

    function spy(target, name) {
        return createTemporaryObject(spyComponent, testCase, { target: target, signalName: name })
    }

    function all(item, name) {
        const own = item.objectName === name ? [item] : []
        return [...item.children].reduce((found, child) => found.concat(all(child, name)), own)
    }

    function part(item, name) {
        const found = findChild(item, name)
        verify(found, name)
        return found
    }

    function tiles(host) {
        return [part(host, "accountTileAll"), ...all(host, "accountTile"), part(host, "accountTileAdd")]
    }

    function focused(host) {
        host.strip.focusStrip(Qt.TabFocusReason)
        verify(part(host, "accountStripControl").activeFocus)
        return host
    }

    // --- What it draws --------------------------------------------------------------------------------------------

    function test_the_places_stand_as_drawn() {
        const host = make()
        const places = tiles(host)
        compare(places.length, 5)
        compare(places.map(tile => tile.mapToItem(host.strip, 0, 0).x), [8, 8, 8, 8, 8])
        // 12 above, 8 between, and the line under "All" with 8 around it.
        compare(places.map(tile => tile.mapToItem(host.strip, 0, 0).y), [12, 69, 117, 165, 213])
        compare([places[1].width, places[1].height], [40, 40])
        const line = part(host, "accountLine")
        compare([line.width, line.height, line.mapToItem(host.strip, 0, 0).y], [24, 1, 60])
        compare(part(places[0], "accountWord").text, "All")
        verify(!part(places[0], "accountCircle").visible)
        compare(part(places[1], "accountLetter").text, "W")
        compare(part(places[1], "accountCircle").width, 28)
    }

    function test_what_is_unread_stands_at_the_corner() {
        const host = make()
        const [every, work, , studio] = tiles(host)
        const badge = part(work, "accountBadge")
        verify(badge.visible)
        compare(part(work, "accountUnread").text, "5")
        compare([badge.y, badge.height], [-3, 18])
        compare(badge.x + badge.width, 45)
        verify(badge.width >= 18)
        verify(!part(every, "accountBadge").visible && !part(studio, "accountBadge").visible)
        host.accounts.setProperty(1, "badge", "99+")
        verify(badge.width > 18)
        verify(badge.x > 0, "the letter stays")
        // The sign-in takes its place.
        host.accounts.setProperty(1, "badge", "")
        host.accounts.setProperty(1, "needsSignIn", true)
        verify(!badge.visible && part(work, "accountWarning").visible)
    }

    function test_the_chosen_one_has_the_selection_s_ground_data() {
        return [{ tag: "light", dark: false }, { tag: "dark", dark: true }]
    }

    function test_the_chosen_one_has_the_selection_s_ground(data) {
        Session.dark = data.dark
        const host = make()
        host.accounts.choose(1)
        const [every, work] = tiles(host)
        verify(!part(every, "accountSelection").visible)
        verify(part(work, "accountSelection").visible)
        verify(Qt.colorEqual(part(work, "accountCircle").color, Theme.pane))
        verify(Qt.colorEqual(part(every, "accountWord").color, Theme.muted))
        host.accounts.choose(0)
        verify(Qt.colorEqual(part(every, "accountWord").color, Theme.text))
        verify(Qt.colorEqual(part(work, "accountCircle").color, Theme.avatar))
    }

    function test_the_hint_stands_beside_the_strip() {
        const host = make()
        const work = tiles(host)[1]
        mouseMove(work, 20, 20)
        const hint = part(work, "accountHint")
        tryVerify(() => hint.visible)
        compare(hint.text, "Work, alex@example.com, 5 unread")
        verify(hint.x >= work.width)
    }

    function test_screen_readers_hear_each_place() {
        const host = make()
        const [every, work, , , add] = tiles(host)
        compare([every.Accessible.name, every.Accessible.checked], ["All accounts, 8 unread", true])
        compare([work.Accessible.name, work.Accessible.checked], ["Work, alex@example.com, 5 unread", false])
        compare([work.Accessible.role, add.Accessible.role], [Accessible.Button, Accessible.Button])
        compare([add.Accessible.name, add.Accessible.checkable], ["Add an account", false])
        compare(host.strip.Accessible.name, "Accounts")
    }

    // --- The pointer ----------------------------------------------------------------------------------------------

    function test_a_click_chooses() {
        const host = make()
        const chosen = spy(host.strip, "chosen")
        const add = spy(host.strip, "addRequested")
        const places = tiles(host)
        mouseClick(places[2])
        compare(host.accounts.calls, ["choose 2"])
        compare(chosen.signalArguments[0][0], false)
        verify(!part(host, "accountStripControl").visualFocus, "no ring for a click")
        mouseClick(places[4])
        compare(add.count, 1)
        compare(chosen.count, 1)
        compare(host.accounts.calls, ["choose 2"])
    }

    function test_a_right_click_asks_for_the_menu() {
        const host = make()
        const menu = spy(host.strip, "menuRequested")
        const places = tiles(host)
        mouseClick(places[3], 10, 10, Qt.RightButton)
        compare(menu.signalArguments[0][0], "studio")
        compare(menu.signalArguments[0][3], false)
        mouseClick(places[0], 10, 10, Qt.RightButton)
        mouseClick(places[4], 10, 10, Qt.RightButton)
        compare(menu.count, 1, "the others have none")
        compare(host.accounts.calls, [])
    }

    function test_an_account_is_dragged_to_another_place() {
        const host = make()
        const work = tiles(host)[1]
        const line = part(host, "accountMoveLine")
        mousePress(work, 20, 20)
        mouseMove(work, 20, 40, -1, Qt.LeftButton)
        mouseMove(work, 20, 60, -1, Qt.LeftButton)
        mouseMove(work, 20, 120, -1, Qt.LeftButton)
        tryVerify(() => host.strip.moveTo === 3)
        verify(line.visible)
        mouseRelease(work, 20, 120)
        compare(host.accounts.calls, ["moveAccount 1 3"])
        verify(!line.visible)
        compare(host.accounts.get(3).accountId, "work")
        tryCompare(host.strip, "at", 3)
    }

    function test_nothing_is_dragged_above_all_of_them() {
        const host = make()
        const home = tiles(host)[2]
        mousePress(home, 20, 20)
        mouseMove(home, 20, 0, -1, Qt.LeftButton)
        mouseMove(home, 20, -20, -1, Qt.LeftButton)
        mouseMove(home, 20, -110, -1, Qt.LeftButton)
        tryVerify(() => host.strip.moveTo === 1)
        mouseRelease(home, 20, -110)
        compare(host.accounts.calls, ["moveAccount 2 1"])
        // "All" stays where it is.
        const every = tiles(host)[0]
        host.accounts.calls = []
        mousePress(every, 20, 20)
        mouseMove(every, 20, 60, -1, Qt.LeftButton)
        mouseMove(every, 20, 120, -1, Qt.LeftButton)
        mouseRelease(every, 20, 120)
        verify(!host.accounts.calls.some(call => call.startsWith("move")))
    }

    function test_the_row_under_a_point() {
        const host = make()
        const middle = (tile) => tile.mapToItem(host.strip, 20, 20)
        const places = tiles(host)
        compare([0, 1, 3].map(row => host.strip.rowAt(middle(places[row]))), [0, 1, 3])
        compare(host.strip.rowAt(middle(places[4])), -1, "the plus")
        compare(host.strip.rowAt(Qt.point(2, 30)), -1)
        host.strip.dropRow = 1
        verify(places[1].dropMarked && part(places[1], "accountSelection").visible)
        compare(host.accounts.calls, ["openFor 1"])
        host.strip.dropRow = -1
        compare(host.accounts.calls, ["openFor 1"], "whoever drags says when it is over")
    }

    // --- The keyboard ---------------------------------------------------------------------------------------------

    function test_the_keys_walk_and_choose() {
        const host = make()
        host.accounts.choose(2)
        host.accounts.calls = []
        focused(host)
        compare(host.strip.at, 2, "they come to what is chosen")
        const chosen = spy(host.strip, "chosen")
        const add = spy(host.strip, "addRequested")
        keyClick(Qt.Key_Up)
        compare(host.strip.at, 1)
        compare(host.accounts.calls, [], "walking chooses nothing")
        keyClick(Qt.Key_Space)
        compare(host.accounts.calls, ["choose 1"])
        compare(chosen.signalArguments[0][0], true)
        keyClick(Qt.Key_Home)
        keyClick(Qt.Key_Up)
        compare(host.strip.at, 0)
        keyClick(Qt.Key_Return)
        compare(host.accounts.calls, ["choose 1", "choose 0"])
        keyClick(Qt.Key_End)
        keyClick(Qt.Key_Down)
        compare(host.strip.at, 4)
        keyClick(Qt.Key_Enter, Qt.KeypadModifier)
        compare(add.count, 1)
        compare(host.accounts.calls.length, 2)
    }

    function test_alt_and_the_arrows_move_an_account() {
        const host = focused(make())
        keyClick(Qt.Key_Down)
        keyClick(Qt.Key_Down, Qt.AltModifier)
        compare(host.accounts.calls, ["moveAccount 1 2"])
        tryCompare(host.strip, "at", 2)
        compare(host.strip.held, "work", "the keys go with it")
        keyClick(Qt.Key_Up, Qt.AltModifier)
        tryCompare(host.strip, "at", 1)
        compare(host.accounts.get(1).accountId, "work")
    }

    function test_the_menu_key() {
        const host = focused(make())
        const menu = spy(host.strip, "menuRequested")
        keyClick(Qt.Key_Menu)
        compare(menu.count, 0, "all of them have none")
        keyClick(Qt.Key_Down)
        keyClick(Qt.Key_Menu)
        keyClick(Qt.Key_F10, Qt.ShiftModifier)
        compare(menu.count, 2)
        compare([menu.signalArguments[0][0], menu.signalArguments[0][3]], ["work", true])
    }

    function test_the_keys_stay_with_their_account() {
        const host = focused(make())
        keyClick(Qt.Key_End)
        keyClick(Qt.Key_Up)
        compare(host.strip.held, "studio")
        host.accounts.remove(1)
        host.accounts.rowsMoved()
        tryCompare(host.strip, "at", 2)
        // It goes: the one in its place, or the last.
        host.accounts.remove(2)
        host.accounts.rowsMoved()
        tryCompare(host.strip, "at", 1)
        compare(host.strip.held, "home")
        // On the plus they stay on the plus.
        keyClick(Qt.Key_End)
        host.accounts.append(host.accounts.one("new", "N", {}))
        host.accounts.rowsMoved()
        tryCompare(host.strip, "at", 3)
    }

    // --- A low window ---------------------------------------------------------------------------------------------

    function test_a_low_window_scrolls_to_the_keys() {
        const host = focused(make({ height: 150 }))
        const scroll = part(host, "accountStripScroll")
        compare(scroll.contentY, 0)
        keyClick(Qt.Key_End)
        const add = part(host, "accountTileAdd")
        const bottom = () => add.mapToItem(host.strip, 0, add.height).y
        tryVerify(() => bottom() <= host.strip.height)
        keyClick(Qt.Key_Home)
        tryCompare(scroll, "contentY", 0)
    }

    function test_large_text_keeps_the_letters_inside() {
        Session.textScale = 2
        const host = make()
        for (const tile of all(host, "accountTile")) {
            const letter = part(tile, "accountLetter")
            verify(letter.width <= part(tile, "accountCircle").width)
            verify(part(tile, "accountCircle").width <= tile.width)
        }
        const word = part(host, "accountWord")
        verify(word.width <= Theme.accountStripWidth)
    }
}
