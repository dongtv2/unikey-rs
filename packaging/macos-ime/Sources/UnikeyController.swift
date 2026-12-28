// SPDX-License-Identifier: GPL-3.0-or-later
import Cocoa
import InputMethodKit

/// One controller per text field that is being typed into. The word under construction is
/// shown as "marked text" (underlined) and only committed when the word ends, so the app
/// never sees Backspace-and-retype sequences.
@objc(UnikeyController)
final class UnikeyController: IMKInputController {
    private var engine: OpaquePointer?
    private var composing: [Character] = []

    private static let telex = 0, vni = 3
    private static let outCap = 256

    override init!(server: IMKServer!, delegate: Any!, client inputClient: Any!) {
        super.init(server: server, delegate: delegate, client: inputClient)
        engine = unikey_engine_new()
    }

    deinit {
        if let engine { unikey_engine_free(engine) }
    }

    // MARK: Key handling

    override func recognizedEvents(_ sender: Any!) -> Int {
        Int(NSEvent.EventTypeMask.keyDown.rawValue)
    }

    override func handle(_ event: NSEvent!, client sender: Any!) -> Bool {
        guard let event, event.type == .keyDown, let client = sender as? IMKTextInput,
              let engine
        else { return false }

        let mods = event.modifierFlags.intersection(.deviceIndependentFlagsMask)
        // Shortcuts (Cmd/Ctrl/Option) are not text: end the word and let the app see them.
        if !mods.isDisjoint(with: [.command, .control, .option]) {
            finishWord(client)
            return false
        }

        // Backspace edits the composition instead of the document.
        if event.keyCode == 51 {
            guard !composing.isEmpty else { return false }
            var backspaces = 0
            var out = [CChar](repeating: 0, count: Self.outCap)
            let consumed = unikey_engine_process_backspace(engine, &backspaces, &out, out.count)
            if consumed == 1 {
                apply(backspaces: backspaces, text: String(cString: out))
            } else {
                composing.removeLast()
            }
            show(client)
            return true
        }

        guard let chars = event.characters, chars.unicodeScalars.count == 1,
              let scalar = chars.unicodeScalars.first,
              scalar.value >= 0x20, scalar.value < 0x7F
        else {
            // Arrows, Return, Tab, Esc, function keys...: end the word.
            finishWord(client)
            return false
        }

        let ch = scalar.value
        var backspaces = 0
        var out = [CChar](repeating: 0, count: Self.outCap)
        let consumed = unikey_engine_process_char(engine, ch, &backspaces, &out, out.count)
        let endsWord = unikey_char_ends_word(ch) == 1

        if consumed == 1 {
            // The engine's text already includes the character that was typed.
            apply(backspaces: backspaces, text: String(cString: out))
        } else if endsWord {
            // Nothing to rewrite: commit the word and let the app handle the key itself.
            finishWord(client)
            return false
        } else {
            composing.append(Character(scalar))
        }

        if endsWord {
            commit(client)
        } else {
            show(client)
        }
        return true
    }

    // MARK: Composition

    private func apply(backspaces: Int, text: String) {
        composing.removeLast(min(backspaces, composing.count))
        composing.append(contentsOf: text)
    }

    private func show(_ client: IMKTextInput) {
        let s = String(composing)
        client.setMarkedText(
            // Same attributes as Apple's own input methods: the clause segment tells
            // web-based terminals which part is being composed.
            NSAttributedString(string: s, attributes: [
                .underlineStyle: NSUnderlineStyle.single.rawValue,
                .markedClauseSegment: 0,
            ]),
            selectionRange: NSRange(location: s.utf16.count, length: 0),
            replacementRange: NSRange(location: NSNotFound, length: 0))
    }

    private func commit(_ client: IMKTextInput) {
        if !composing.isEmpty {
            client.insertText(String(composing),
                              replacementRange: NSRange(location: NSNotFound, length: 0))
        }
        composing.removeAll()
        if let engine { unikey_engine_reset(engine) }
    }

    private func finishWord(_ client: IMKTextInput) {
        commit(client)
    }

    override func commitComposition(_ sender: Any!) {
        if let client = sender as? IMKTextInput { commit(client) }
    }

    override func activateServer(_ sender: Any!) {
        composing.removeAll()
        if let engine { unikey_engine_reload(engine) }
    }

    override func deactivateServer(_ sender: Any!) {
        commitComposition(sender)
    }

    // MARK: Menu (input menu in the menu bar)

    override func menu() -> NSMenu! {
        let menu = NSMenu()
        let method = unikey_config_input_method()
        let items: [(String, Int32, Selector)] = [
            ("Telex", 0, #selector(pickMethod(_:))),
            ("VNI", 3, #selector(pickMethod(_:))),
        ]
        for (title, tag, action) in items {
            let item = NSMenuItem(title: title, action: action, keyEquivalent: "")
            item.target = self
            item.tag = Int(tag)
            item.state = method == tag ? .on : .off
            menu.addItem(item)
        }
        menu.addItem(.separator())
        let tone = NSMenuItem(title: "Kiểu bỏ dấu mới (hoà, thuý)",
                              action: #selector(toggleModernTone(_:)), keyEquivalent: "")
        tone.target = self
        tone.state = unikey_config_modern_tone() == 1 ? .on : .off
        menu.addItem(tone)
        return menu
    }

    @objc private func pickMethod(_ item: NSMenuItem) {
        unikey_config_set_input_method(Int32(item.tag))
        if let engine { unikey_engine_reload(engine) }
    }

    @objc private func toggleModernTone(_ item: NSMenuItem) {
        unikey_config_set_modern_tone(item.state == .on ? 0 : 1)
        if let engine { unikey_engine_reload(engine) }
    }
}
