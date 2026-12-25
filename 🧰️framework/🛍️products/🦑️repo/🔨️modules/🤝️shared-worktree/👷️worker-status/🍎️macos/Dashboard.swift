import AppKit

/// 🧾️ What the menu shows of the events of `📜️script.ts dashboard <verb>` (`🧬️dashboard.json#/$defs/event`).
struct DashboardState: Equatable {
    var phase = ""
    var address: String?
    var reason: String?
    var stoppable = false

    mutating func apply(_ event: Row) {
        switch event.text("state") {
        case "starting": phase = "starting"; reason = nil
        case "running": phase = "running"; address = event.text("url"); stoppable = (event["stoppable"] as? Bool) == true; reason = nil
        case "opened": phase = address == nil ? "" : "running"; reason = nil
        case "stopped": phase = ""; address = nil; stoppable = false; reason = nil
        case "failed": phase = "failed"; reason = event.object("error")?.text(Language.code == "de" ? "de" : "en")
        default: return
        }
    }

    var line: String? {
        switch phase {
        case "starting": return L("Dashboard · Starting…", "Dashboard · Wird gestartet…")
        case "running": return L("Web dashboard · Running", "Web-Dashboard · Läuft") + (address.map { " · \($0)" } ?? "")
        case "failed": return L("Dashboard · Failed", "Dashboard · Fehlgeschlagen") + (reason.map { " · \($0)" } ?? "")
        default: return nil
        }
    }

    static func selfTest(_ path: String) -> Bool {
        guard let data = FileManager.default.contents(atPath: path), let fixture = (try? JSONSerialization.jsonObject(with: data)) as? Row else { return false }
        var state = DashboardState()
        let phases = fixture.rows("events").map { event -> String in state.apply(event); return state.phase }
        return phases == ["starting", "running", "running", "", "failed"] && state.line != nil
    }
}

/// 🎛️ The dashboard entries of the status menu: web first, then the terminal; every action is one run of the launcher in the worktree, whose events drive the status line.
@MainActor
final class DashboardMenu: NSObject, NSMenuDelegate {
    private let web = NSMenuItem()
    private let terminal = NSMenuItem()
    private let status = NSMenuItem()
    private let halt = NSMenuItem()
    private var state = DashboardState()
    private var busy = false

    func insert(into menu: NSMenu, at index: Int) {
        configure(web, L("Open dashboard", "Dashboard öffnen"), #selector(openWeb), "d", L("Open the repo dashboard in the browser", "Das Repo-Dashboard im Browser öffnen"))
        configure(terminal, L("Open dashboard in terminal", "Dashboard im Terminal öffnen"), #selector(openTerminal), "t", L("Open the repo dashboard in a terminal", "Das Repo-Dashboard in einem Terminal öffnen"))
        configure(halt, L("Stop web dashboard", "Web-Dashboard beenden"), #selector(stop), ".", L("Stop the web dashboard started from this menu", "Das aus diesem Menü gestartete Web-Dashboard beenden"))
        status.target = self
        status.action = #selector(openWeb)
        for (offset, entry) in [web, terminal, status, halt, NSMenuItem.separator()].enumerated() { menu.insertItem(entry, at: index + offset) }
        render()
    }

    private func configure(_ entry: NSMenuItem, _ title: String, _ action: Selector, _ key: String, _ label: String) {
        entry.title = title
        entry.action = action
        entry.target = self
        entry.keyEquivalent = key
        entry.toolTip = label
        entry.setAccessibilityLabel(label)
    }

    private func render() {
        status.isHidden = state.line == nil
        status.title = state.line ?? ""
        status.toolTip = state.line
        halt.isHidden = !state.stoppable
    }

    func menuWillOpen(_ menu: NSMenu) { if !busy { run("status") } }

    @objc private func openWeb() { run("web") }
    @objc private func openTerminal() { run("tui") }
    @objc private func stop() { run("stop") }

    private func receive(_ event: Row) {
        state.apply(event)
        render()
    }

    private func fail(_ en: String, _ de: String) {
        busy = false
        receive(["state": "failed", "error": ["en": en, "de": de]])
    }

    private func run(_ verb: String) {
        let environment = ProcessInfo.processInfo.environment
        let home = NSHomeDirectory() as NSString
        let programs = ["/usr/local/bin/repo", home.appendingPathComponent(".local/share/semio/launcher/bin/repo"), home.appendingPathComponent(".local/bin/repo")]
        guard let worktree = environment["SEMIO_WORKSPACE_ROOT"], let program = programs.first(where: { FileManager.default.isExecutableFile(atPath: $0) }) else {
            fail("The worktree or the repo program of this menu is unknown", "Der Arbeitsbaum oder das repo-Programm dieses Menüs ist unbekannt")
            return
        }
        let process = Process()
        process.executableURL = URL(fileURLWithPath: program)
        process.arguments = ["./📜️script.ts", "dashboard", verb]
        process.currentDirectoryURL = URL(fileURLWithPath: worktree).appendingPathComponent("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status")
        var child = environment
        child["SEMIO_LANGUAGE"] = Language.code
        process.environment = child
        let output = Pipe()
        process.standardOutput = output
        process.standardError = FileHandle.nullDevice
        let action = verb == "web" || verb == "tui"
        if action { busy = true; receive(["state": "starting"]) }
        do { try process.run() } catch {
            fail("The dashboard launcher did not start", "Der Dashboard-Starter startete nicht")
            return
        }
        Thread.detachNewThread { [weak self] in
            var pending = Data()
            var answered = false
            while true {
                let chunk = output.fileHandleForReading.availableData
                if chunk.isEmpty { break }
                pending.append(chunk)
                while let end = pending.firstIndex(of: 0x0A) {
                    let slice = pending[pending.startIndex..<end]
                    if let event = (try? JSONSerialization.jsonObject(with: slice)) as? Row {
                        answered = true
                        DispatchQueue.main.async { self?.receive(event) }
                    }
                    pending.removeSubrange(pending.startIndex...end)
                }
            }
            process.waitUntilExit()
            let status = process.terminationStatus
            DispatchQueue.main.async {
                guard let self else { return }
                if action { self.busy = false }
                if action && !answered { self.fail("The launcher ended with exit code \(status)", "Der Starter endete mit Exitcode \(status)") }
            }
        }
    }
}
