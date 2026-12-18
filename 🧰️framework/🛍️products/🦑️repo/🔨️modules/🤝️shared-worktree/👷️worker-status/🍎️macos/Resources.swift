import AppKit

/// 📏 Display rules for power, load, bytes and age.
enum Measure {
    static func bytes(_ value: Int64?) -> String {
        guard let value else { return "–" }
        return ByteCountFormatter.string(fromByteCount: value, countStyle: .file)
    }

    static func watts(_ row: Row?) -> String {
        guard let row else { return L("No outlet", "Keine Steckdose") }
        guard row.flag("on") != false else { return L("Off", "Aus") }
        guard let watts = row["watts"] as? NSNumber else { return L("Unknown", "Unbekannt") }
        return String(format: "%.1f W", watts.doubleValue)
    }

    static func cpu(_ row: Row?) -> String {
        guard let row else { return "–" }
        let busy = (row["busy"] as? NSNumber).map { String(format: "%.0f %%", $0.doubleValue * 100) }
        let load = (row["load"] as? NSNumber).map { String(format: L("load %.1f", "Last %.1f"), $0.doubleValue) }
        return [busy, load].compactMap { $0 }.joined(separator: " · ").isEmpty ? "–" : [busy, load].compactMap { $0 }.joined(separator: " · ")
    }

    static func memory(_ row: Row?) -> String {
        guard let row, let used = row.number("usedBytes"), let total = row.number("totalBytes") else { return "–" }
        return "\(bytes(used)) / \(bytes(total))" + (row.text("pressure").map { " · \($0)" } ?? "")
    }

    static func age(_ milliseconds: Int64?) -> String {
        guard let milliseconds else { return L("never", "nie") }
        let seconds = max(0, Int(Date().timeIntervalSince1970 - Double(milliseconds) / 1000))
        return seconds < 90 ? L("\(seconds) s ago", "vor \(seconds) s") : seconds < 5400 ? L("\(seconds / 60) min ago", "vor \(seconds / 60) min") : L("\(seconds / 3600) h ago", "vor \(seconds / 3600) h")
    }

    static func text(_ label: Row?) -> String { label?.text(Language.code ?? "en") ?? "" }

    static func strings(_ row: Row?, _ key: String) -> [String] { row?[key] as? [String] ?? [] }

    static func hostName(_ row: Row) -> String {
        let names = row.object("identity")?.object("names")
        return names?.text("local") ?? names?.text("computer") ?? names?.text("host") ?? row.text("host") ?? "–"
    }

    static func issueText(_ issue: Row) -> String { L(issue.text("en") ?? "", issue.text("de") ?? "") }

    static func detail(_ row: Row) -> String? {
        guard row.text("fleetName") != nil else { return nil }
        let identity = row.object("identity")
        let names = identity?.object("names")
        var lines = [row.text("fleetName") ?? "", row.object("declared")?.text("hardware") ?? ""]
        lines += [L("Computer name", "Computername") + ": " + (names?.text("computer") ?? "–"), L("Local host name", "Lokaler Hostname") + ": " + (names?.text("local") ?? "–"), L("Host name", "Hostname") + ": " + (names?.text("host") ?? "–")]
        lines += ["IP: " + (strings(identity, "ipv4") + strings(identity, "ipv6")).joined(separator: ", "), "MAC: " + strings(identity, "macs").joined(separator: ", "), L("Model", "Modell") + ": " + (identity?.text("model") ?? "–"), "RustDesk: " + (identity?.text("rustdeskId") ?? "–")]
        for issue in row.rows("issues") {
            lines.append("⚠︎ " + issueText(issue))
            if let fix = issue.text("fix") { lines.append("   → " + fix) }
        }
        return lines.filter { !$0.isEmpty }.joined(separator: "\n")
    }
}

/// 🧱 A table pane with fixed columns whose cells are computed from one row.
final class TablePane: NSObject, NSTableViewDataSource, NSTableViewDelegate {
    let table = NSTableView()
    let scroll = NSScrollView()
    var rows: [Row] = []
    private let cell: (Row, String) -> String
    var selectionChanged: (() -> Void)?
    var activated: ((Row) -> Void)?
    var tooltip: ((Row) -> String?)?

    init(columns: [(String, String, CGFloat)], label: String, cell: @escaping (Row, String) -> String) {
        self.cell = cell
        super.init()
        for (identifier, title, width) in columns {
            let column = NSTableColumn(identifier: NSUserInterfaceItemIdentifier(identifier))
            column.title = title
            column.width = width
            table.addTableColumn(column)
        }
        table.dataSource = self
        table.delegate = self
        table.usesAlternatingRowBackgroundColors = true
        table.target = self
        table.doubleAction = #selector(activate)
        table.setAccessibilityLabel(label)
        scroll.documentView = table
        scroll.hasVerticalScroller = true
        scroll.hasHorizontalScroller = true
    }

    func numberOfRows(in tableView: NSTableView) -> Int { rows.count }

    @objc func activate() {
        let index = table.clickedRow
        if index >= 0 && index < rows.count { activated?(rows[index]) }
    }

    func tableView(_ tableView: NSTableView, viewFor tableColumn: NSTableColumn?, row index: Int) -> NSView? {
        let field = NSTextField(labelWithString: cell(rows[index], tableColumn?.identifier.rawValue ?? ""))
        field.lineBreakMode = .byTruncatingTail
        field.toolTip = tooltip?(rows[index])
        return field
    }

    func tableViewSelectionDidChange(_ notification: Notification) { selectionChanged?() }
}

/// 🖥️ Every fleet machine with its fleet name, host name, address, RustDesk ID, consistency issues, outlet, power, CPU, memory, disk and repo storage, read with the `machines` request. Double click opens `rustdesk://<id>`; the button copies the ID.
@MainActor
final class MachinesPane: NSObject {
    let view: NSView
    private let status = NSTextField(labelWithString: "")
    private let copy = NSButton(title: L("Copy RustDesk ID", "RustDesk-ID kopieren"), target: nil, action: nil)
    private let pane = TablePane(columns: [
        ("machine", L("Fleet name", "Fleet-Name"), 140), ("host", L("Host name", "Hostname"), 190), ("ip", "IP", 120), ("rustdesk", "RustDesk", 100), ("issues", L("Issues", "Probleme"), 70),
        ("outlet", L("Outlet", "Steckdose"), 200), ("power", L("Power", "Leistung"), 80),
        ("cpu", "CPU", 110), ("memory", L("Memory", "Arbeitsspeicher"), 170), ("disk", L("Disk free", "Datenträger frei"), 100),
        ("storage", L("Repo storage · cache", "Repo-Speicher · Cache"), 160), ("age", L("Observed", "Beobachtet"), 90),
    ], label: L("Fleet machines", "Fleet-Maschinen")) { row, column in
        switch column {
        case "machine": return (row.text("fleetName") ?? row.text("origin") ?? "–") + (row.flag("fresh") == false ? " ⚠︎" : "")
        case "host": return row.text("origin") == "–" ? "–" : Measure.hostName(row)
        case "ip": return Measure.strings(row.object("identity"), "ipv4").joined(separator: ", ").isEmpty ? (row.object("declared")?.text("ipv4").map { $0 + " ?" } ?? "–") : Measure.strings(row.object("identity"), "ipv4").joined(separator: ", ")
        case "rustdesk": return row.object("identity")?.text("rustdeskId") ?? "–"
        case "issues": let count = row.rows("issues").count; return count == 0 ? (row.text("fleetName") == nil ? "–" : "0") : "⚠︎ \(count)"
        case "outlet": return row.object("power")?.text("label") ?? row.text("outletLabel") ?? "–"
        case "power": return Measure.watts(row.object("power") ?? (row["outletWatts"] == nil ? nil : ["watts": row["outletWatts"] as Any, "on": row["outletOn"] as Any]))
        case "cpu": return Measure.cpu(row.object("cpu"))
        case "memory": return Measure.memory(row.object("memory"))
        case "disk": return Measure.bytes(row.object("disk")?.number("freeBytes"))
        case "storage": return row.object("storage").map { "\(Measure.bytes($0.number("totalBytes"))) · \(Measure.bytes($0.number("cacheBytes")))" } ?? "–"
        default: return Measure.age(row.object("cpu")?.number("atMs") ?? row.object("memory")?.number("atMs") ?? row.object("power")?.number("atMs"))
        }
    }
    private var reading = false
    var latest: Row?
    var changed: ((Row) -> Void)?

    override init() {
        let refresh = NSButton(title: L("Refresh", "Aktualisieren"), target: nil, action: nil)
        copy.isEnabled = false
        copy.setAccessibilityLabel(L("Copy the RustDesk ID of the selected machine", "RustDesk-ID der ausgewählten Maschine kopieren"))
        let bar = NSStackView(views: [refresh, copy, status])
        let stack = NSStackView(views: [bar, pane.scroll])
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.edgeInsets = NSEdgeInsets(top: 8, left: 8, bottom: 8, right: 8)
        pane.scroll.translatesAutoresizingMaskIntoConstraints = false
        view = stack
        super.init()
        pane.scroll.widthAnchor.constraint(equalTo: stack.widthAnchor, constant: -16).isActive = true
        refresh.target = self
        refresh.action = #selector(read)
        copy.target = self
        copy.action = #selector(copyRustdesk)
        pane.tooltip = { Measure.detail($0) }
        pane.selectionChanged = { [weak self] in self?.copy.isEnabled = self?.selectedRustdesk() != nil }
        pane.activated = { row in
            guard let id = row.object("identity")?.text("rustdeskId"), let url = URL(string: "rustdesk://\(id)") else { return }
            NSWorkspace.shared.open(url)
        }
    }

    private func selectedRustdesk() -> String? {
        let index = pane.table.selectedRow
        return index >= 0 && index < pane.rows.count ? pane.rows[index].object("identity")?.text("rustdeskId") : nil
    }

    @objc func copyRustdesk() {
        guard let id = selectedRustdesk() else { return }
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(id, forType: .string)
        status.stringValue = L("Copied RustDesk ID \(id)", "RustDesk-ID \(id) kopiert")
    }

    @objc func read() {
        guard !reading else { return }
        reading = true
        status.stringValue = L("Reading machines…", "Maschinen werden gelesen…")
        Thread.detachNewThread { [weak self] in
            let answer = try? ServiceConnection.request(["op": "machines"], timeoutSeconds: 20)
            DispatchQueue.main.async {
                guard let self else { return }
                self.reading = false
                guard let value = answer?.object("value") else { self.status.stringValue = L("Machines unavailable. Previous view retained.", "Maschinen nicht verfügbar. Vorherige Ansicht beibehalten."); return }
                self.latest = value
                let unbound: [Row] = value.rows("outlets").filter { $0["origin"] is NSNull || $0["origin"] == nil }.map {
                    ["origin": "–", "outletLabel": $0.text("label") ?? "\($0.text("device") ?? "")·\($0.number("channel") ?? 0)", "outletWatts": $0["watts"] as Any, "outletOn": $0["on"] as Any, "fresh": true]
                }
                self.pane.rows = value.rows("machines") + unbound
                self.pane.table.reloadData()
                let total = value.rows("machines").compactMap { ($0.object("power")?["watts"] as? NSNumber)?.doubleValue }.reduce(0, +)
                self.status.stringValue = String(format: L("%d machines · %.0f W measured · %@", "%d Maschinen · %.0f W gemessen · %@"), value.rows("machines").count, total, Presentation.time(value.number("observedAtMs")))
                    + (value.flag("partial") == true ? " · " + L("partial", "unvollständig") : "")
                self.changed?(value)
            }
        }
    }
}

/// 💽 This machine's repo storage by category, and the clear targets with preview, confirmation, progress and cancellation.
@MainActor
final class StoragePane: NSObject {
    let view: NSView
    private let status = NSTextField(labelWithString: "")
    private let targets = NSPopUpButton()
    private let preview = NSButton()
    private let clear = NSButton()
    private let cancel = NSButton()
    private let progress = NSProgressIndicator()
    private var running: ServiceConnection?
    private let clearPlugin = NSButton()
    private let plugins = TablePane(columns: [
        ("plugin", L("Plugin", "Plugin"), 220), ("bytes", L("Caches", "Caches"), 100), ("exclusive", L("Own packages", "Eigene Pakete"), 110),
        ("used", L("Last used", "Zuletzt verwendet"), 120), ("unused", L("Unused", "Unbenutzt"), 80),
    ], label: L("Plugin caches", "Plugin-Caches")) { row, column in
        switch column {
        case "plugin": return row.text("id") ?? ""
        case "bytes": return Measure.bytes(row.number("bytes"))
        case "exclusive": return Measure.bytes(row.number("exclusiveDependencyBytes"))
        case "used": return Measure.age(row.number("lastUsedMs"))
        default: return row.flag("held") == true ? L("in use", "in Gebrauch") : row.flag("unused") == true ? L("yes", "ja") : L("no", "nein")
        }
    }
    private let pane = TablePane(columns: [
        ("category", L("Category", "Kategorie"), 240), ("kind", L("Kind", "Art"), 80), ("size", L("Size", "Größe"), 100),
        ("files", L("Files", "Dateien"), 80), ("clearable", L("Cleared by", "Geleert durch"), 200),
    ], label: L("Repo storage of this machine", "Repo-Speicher dieser Maschine")) { row, column in
        switch column {
        case "category": return Measure.text(row.object("label")).isEmpty ? (row.text("id") ?? "") : Measure.text(row.object("label"))
        case "kind": return row.text("kind") == "cache" ? L("Cache", "Cache") : row.text("kind") == "source" ? L("Source", "Quelle") : L("State", "Zustand")
        case "size": return Measure.bytes(row.number("bytes"))
        case "files": return row.number("files").map(String.init) ?? "–"
        default: return row.text("clearable") ?? "–"
        }
    }

    override init() {
        let refresh = NSButton(title: L("Refresh", "Aktualisieren"), target: nil, action: nil)
        progress.style = .spinning
        progress.controlSize = .small
        progress.isDisplayedWhenStopped = false
        for (button, title) in [(preview, L("Preview", "Vorschau")), (clear, L("Clear…", "Leeren…")), (cancel, L("Cancel", "Abbrechen"))] { button.title = title; button.bezelStyle = .rounded }
        cancel.isEnabled = false
        clearPlugin.title = L("Clear selected plugin…", "Ausgewähltes Plugin leeren…")
        clearPlugin.bezelStyle = .rounded
        clearPlugin.isEnabled = false
        targets.setAccessibilityLabel(L("Cache to clear", "Zu leerender Cache"))
        let bar = NSStackView(views: [refresh, status])
        let actions = NSStackView(views: [targets, preview, clear, cancel, progress])
        let pluginActions = NSStackView(views: [clearPlugin])
        let stack = NSStackView(views: [bar, pane.scroll, plugins.scroll, pluginActions, actions])
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.edgeInsets = NSEdgeInsets(top: 8, left: 8, bottom: 8, right: 8)
        pane.scroll.translatesAutoresizingMaskIntoConstraints = false
        view = stack
        super.init()
        pane.scroll.widthAnchor.constraint(equalTo: stack.widthAnchor, constant: -16).isActive = true
        plugins.scroll.translatesAutoresizingMaskIntoConstraints = false
        plugins.scroll.widthAnchor.constraint(equalTo: stack.widthAnchor, constant: -16).isActive = true
        plugins.selectionChanged = { [weak self] in MainActor.assumeIsolated { guard let self else { return }; self.clearPlugin.isEnabled = self.selectedPlugin != nil && self.running == nil } }
        for (button, action) in [(clearPlugin, #selector(confirmPluginClear)), (refresh, #selector(read)), (preview, #selector(plan)), (clear, #selector(confirmClear)), (cancel, #selector(stop))] { button.target = self; button.action = action }
    }

    private var target: String? { targets.selectedItem?.representedObject as? String }
    private var selectedPlugin: String? { plugins.table.selectedRow >= 0 && plugins.table.selectedRow < plugins.rows.count ? plugins.rows[plugins.table.selectedRow].text("id") : nil }

    @objc func read() {
        status.stringValue = L("Measuring repo storage…", "Repo-Speicher wird gemessen…")
        Thread.detachNewThread { [weak self] in
            let answer = try? ServiceConnection.request(["op": "storage"], timeoutSeconds: 90)
            DispatchQueue.main.async {
                guard let self else { return }
                guard let value = answer?.object("value"), let storage = value.object("storage") else { self.status.stringValue = L("Storage unavailable.", "Speicher nicht verfügbar."); return }
                self.pane.rows = storage.rows("categories")
                self.pane.table.reloadData()
                self.plugins.rows = storage.rows("plugins").sorted { ($0.number("bytes") ?? 0) > ($1.number("bytes") ?? 0) }
                self.plugins.table.reloadData()
                let chosen = self.target
                self.targets.removeAllItems()
                for entry in value.rows("targets") {
                    self.targets.addItem(withTitle: Measure.text(entry.object("label")))
                    self.targets.lastItem?.representedObject = entry.text("id")
                    self.targets.lastItem?.toolTip = Measure.text(entry.object("description"))
                }
                if let chosen, let index = self.targets.itemArray.firstIndex(where: { $0.representedObject as? String == chosen }) { self.targets.selectItem(at: index) }
                self.status.stringValue = String(format: L("%@ in total · %@ cache · %@ source · %@ state", "%@ gesamt · %@ Cache · %@ Quelle · %@ Zustand"),
                    Measure.bytes(storage.number("totalBytes")), Measure.bytes(storage.number("cacheBytes")), Measure.bytes(storage.number("sourceBytes")), Measure.bytes(storage.number("stateBytes")))
                    + (storage.flag("partial") == true ? " · " + L("partial", "unvollständig") : "")
            }
        }
    }

    private func planned(_ chosen: String? = nil, scope: String? = nil, _ done: @escaping (Row?) -> Void) {
        guard let target = chosen ?? target else { return }
        var request: Row = ["op": "clear-plan", "target": target]
        if let scope { request["scope"] = scope }
        Thread.detachNewThread {
            let answer = try? ServiceConnection.request(request, timeoutSeconds: 600)
            DispatchQueue.main.async { done(answer?.flag("ok") == true ? answer?.object("value") : nil) }
        }
    }

    @objc private func plan() {
        status.stringValue = L("Calculating…", "Wird berechnet…")
        planned { [weak self] value in
            self?.status.stringValue = value.map { String(format: L("%@ would be freed", "%@ würden frei"), Measure.bytes($0.number("bytes"))) } ?? L("No preview available.", "Keine Vorschau verfügbar.")
        }
    }

    @objc private func confirmClear() {
        guard let target, let window = view.window else { return }
        planned { [weak self] value in
            guard let self else { return }
            let alert = NSAlert()
            alert.messageText = L("Clear \(self.targets.titleOfSelectedItem ?? target)?", "\(self.targets.titleOfSelectedItem ?? target) leeren?")
            alert.informativeText = String(format: L("About %@ will be freed. Held, leased and open files are kept.", "Etwa %@ werden frei. Gehaltene, geleaste und offene Dateien bleiben erhalten."), Measure.bytes(value?.number("bytes")))
            alert.addButton(withTitle: L("Clear", "Leeren"))
            alert.addButton(withTitle: L("Cancel", "Abbrechen"))
            alert.beginSheetModal(for: window) { response in if response == .alertFirstButtonReturn { self.run(target) } }
        }
    }

    @objc private func confirmPluginClear() {
        guard let plugin = selectedPlugin, let window = view.window else { return }
        planned("plugin-outputs", scope: plugin) { [weak self] value in
            guard let self else { return }
            let alert = NSAlert()
            alert.messageText = L("Clear the caches of \(plugin)?", "Caches von \(plugin) leeren?")
            alert.informativeText = String(format: L("About %@ of rebuildable caches will be freed; its packages stay. Held, leased and open files are kept.", "Etwa %@ wiederherstellbare Caches werden frei; seine Pakete bleiben. Gehaltene, geleaste und offene Dateien bleiben erhalten."), Measure.bytes(value?.number("bytes")))
            alert.addButton(withTitle: L("Clear", "Leeren"))
            alert.addButton(withTitle: L("Cancel", "Abbrechen"))
            alert.beginSheetModal(for: window) { response in if response == .alertFirstButtonReturn { self.run("plugin-outputs", scope: plugin) } }
        }
    }

    private func run(_ target: String, scope: String? = nil) {
        var request: Row = ["op": "clear", "target": target]
        if let scope { request["scope"] = scope }
        let connection = ServiceConnection()
        running = connection
        clear.isEnabled = false
        clearPlugin.isEnabled = false
        cancel.isEnabled = true
        progress.startAnimation(nil)
        status.stringValue = L("Clearing…", "Wird geleert…")
        Thread.detachNewThread { [weak self] in
            var last: Row?
            try? connection.run(request, timeoutSeconds: 3600) { answer in
                last = answer
                DispatchQueue.main.async { if let text = answer.object("value")?.text("message") { self?.status.stringValue = text } }
                return answer.object("value")?.text("phase") == "done" || answer.flag("ok") == false
            }
            DispatchQueue.main.async {
                guard let self else { return }
                let cancelled = self.running !== connection
                self.running = nil
                self.clear.isEnabled = true
                self.cancel.isEnabled = false
                self.progress.stopAnimation(nil)
                self.status.stringValue = cancelled ? L("Cancelled", "Abgebrochen")
                    : last?.object("value")?.text("phase") == "done" ? String(format: L("%@ freed", "%@ freigegeben"), Measure.bytes(last?.object("value")?.number("freedBytes")))
                    : Measure.text(last?.object("error")).isEmpty ? L("Clearing failed.", "Leeren fehlgeschlagen.") : Measure.text(last?.object("error"))
                self.read()
            }
        }
    }

    @objc private func stop() {
        let connection = running
        running = nil
        connection?.cancel()
    }
}
