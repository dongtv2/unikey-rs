// SPDX-License-Identifier: GPL-3.0-or-later
import Cocoa
import InputMethodKit

// The connection name must match InputMethodConnectionName in Info.plist.
let connectionName = Bundle.main.infoDictionary?["InputMethodConnectionName"] as? String ?? ""
let server = IMKServer(name: connectionName, bundleIdentifier: Bundle.main.bundleIdentifier)
if server == nil {
    NSLog("Unikey-RS: cannot start the IMK server (%@)", connectionName)
}
NSApplication.shared.run()
