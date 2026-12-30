import AppKit
let token = try String(contentsOfFile: ".cache/dashboard/access", encoding: .utf8)
guard let page = URL(string: "http://127.0.0.1:7820/#view=topology&token=" + token), NSWorkspace.shared.open(page) else { exit(1) }
