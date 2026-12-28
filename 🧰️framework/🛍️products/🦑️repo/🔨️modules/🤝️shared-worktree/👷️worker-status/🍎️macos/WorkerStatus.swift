import AppKit
import Darwin

/// 🗣️ The language of every text: `SEMIO_LANGUAGE`, else the first preferred language; only English and German exist, there is no default.
enum Language {
    static let code: String? = {
        let chosen = ProcessInfo.processInfo.environment["SEMIO_LANGUAGE"] ?? Locale.preferredLanguages.first.map { String($0.prefix(2)) }
        return chosen == "en" || chosen == "de" ? chosen : nil
    }()
    static func text(_ en: String, _ de: String) -> String { code == "de" ? de : en }
}

func L(_ en: String, _ de: String) -> String { Language.text(en, de) }

typealias Row = [String: Any]

/// 🧩 Typed reads of decoded JSON values.
extension Dictionary where Key == String, Value == Any {
    func text(_ key: String) -> String? { self[key] as? String }
    func number(_ key: String) -> Int64? { (self[key] as? NSNumber).flatMap { CFGetTypeID($0) == CFBooleanGetTypeID() ? nil : $0.int64Value } }
    func object(_ key: String) -> Row? { self[key] as? Row }
    func rows(_ key: String) -> [Row] { self[key] as? [Row] ?? [] }
    func flag(_ key: String) -> Bool? { (self[key] as? NSNumber).flatMap { CFGetTypeID($0) == CFBooleanGetTypeID() ? $0.boolValue : nil } }
}

/// 🔌 One connection to the local interface of the worker status service (`🧬️service.json`): one request line, answer lines until the service closes it, `cancel()` ends it from any thread. Every answer line is parsed inside its own autorelease pool: the watch runs for the life of the app on a detached thread whose pool never drains, so the parsed rows of every snapshot (2000 rows a second) stayed alive (3.4 GB after 7 hours, incident 2026-12-19).
final class ServiceConnection: @unchecked Sendable {
    static var socketPath: String {
        ProcessInfo.processInfo.environment["SEMIO_WORKER_STATUS_SOCKET"]
            ?? (NSHomeDirectory() as NSString).appendingPathComponent("Library/Application Support/semio/fleet/worker-status/status.sock")
    }

    private let lock = NSLock()
    private var descriptor: Int32 = -1

    func cancel() {
        lock.lock(); defer { lock.unlock() }
        if descriptor >= 0 { Darwin.shutdown(descriptor, SHUT_RDWR) }
    }

    func run(_ request: Row, timeoutSeconds: Int, line: (Row) -> Bool) throws {
        let socketDescriptor = Darwin.socket(AF_UNIX, SOCK_STREAM, 0)
        guard socketDescriptor >= 0 else { throw POSIXError(.EIO) }
        lock.lock(); descriptor = socketDescriptor; lock.unlock()
        defer { lock.lock(); Darwin.close(socketDescriptor); descriptor = -1; lock.unlock() }
        var yes: Int32 = 1
        setsockopt(socketDescriptor, SOL_SOCKET, SO_NOSIGPIPE, &yes, socklen_t(MemoryLayout<Int32>.size))
        var timeout = timeval(tv_sec: timeoutSeconds, tv_usec: 0)
        setsockopt(socketDescriptor, SOL_SOCKET, SO_RCVTIMEO, &timeout, socklen_t(MemoryLayout<timeval>.size))
        var address = sockaddr_un()
        address.sun_family = sa_family_t(AF_UNIX)
        let path = Array(Self.socketPath.utf8)
        guard path.count < MemoryLayout.size(ofValue: address.sun_path) else { throw POSIXError(.ENAMETOOLONG) }
        withUnsafeMutableBytes(of: &address.sun_path) { raw in raw.copyBytes(from: path); raw[path.count] = 0 }
        let connected = withUnsafePointer(to: &address) { $0.withMemoryRebound(to: sockaddr.self, capacity: 1) { Darwin.connect(socketDescriptor, $0, socklen_t(MemoryLayout<sockaddr_un>.size)) } }
        guard connected == 0 else { throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .ECONNREFUSED) }
        var payload = try JSONSerialization.data(withJSONObject: request)
        payload.append(0x0A)
        let sent = payload.withUnsafeBytes { Darwin.send(socketDescriptor, $0.baseAddress, $0.count, 0) }
        guard sent == payload.count else { throw POSIXError(.EPIPE) }
        var pending = Data()
        var buffer = [UInt8](repeating: 0, count: 65536)
        while true {
            let count = Darwin.recv(socketDescriptor, &buffer, buffer.count, 0)
            if count < 0 { throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO) }
            if count == 0 { return }
            pending.append(buffer, count: count)
            while let end = pending.firstIndex(of: 0x0A) {
                let slice = pending[pending.startIndex..<end]
                pending.removeSubrange(pending.startIndex...end)
                let finished: Bool = try autoreleasepool {
                    guard let row = try JSONSerialization.jsonObject(with: slice) as? Row else { throw POSIXError(.EBADMSG) }
                    return line(row)
                }
                if finished { return }
            }
        }
    }

    static func request(_ request: Row, timeoutSeconds: Int = 15) throws -> Row {
        var answer: Row?
        try ServiceConnection().run(request, timeoutSeconds: timeoutSeconds) { answer = $0; return true }
        guard let answer else { throw POSIXError(.ENODATA) }
        return answer
    }
}

/// 📋 Display rules shared by the menu, the window and the self-test.
enum Presentation {
    static func state(_ value: String?) -> String {
        switch value {
        case "running": return L("Running", "Läuft")
        case "succeeded": return L("Succeeded", "Erfolgreich")
        case "failed": return L("Failed", "Fehlgeschlagen")
        case "refused": return L("Refused", "Abgelehnt")
        case "interrupted": return L("Interrupted", "Unterbrochen")
        case "stopped": return L("Stopped", "Gestoppt")
        case "missing": return L("Not configured", "Nicht konfiguriert")
        default: return L("Unknown", "Unbekannt")
        }
    }

    static func warning(_ snapshot: Row) -> Bool {
        let components = snapshot.object("components") ?? [:]
        return ["replica", "buildAgent", "mesh"].contains { components.object($0)?.text("state") != "running" }
    }

    static func time(_ milliseconds: Int64?) -> String {
        guard let milliseconds, milliseconds > 0 else { return L("Unknown", "Unbekannt") }
        return DateFormatter.localizedString(from: Date(timeIntervalSince1970: Double(milliseconds) / 1000), dateStyle: .short, timeStyle: .medium)
    }

    static func transcript(_ record: Row) -> String {
        [L("Command", "Befehl"), record.text("command") ?? "", "", "stdout", record.text("stdout") ?? "", "stderr", record.text("stderr") ?? ""].joined(separator: "\n")
    }
}

/// 🌳 One node of the topology outline.
final class TopologyNode: NSObject {
    let title: String
    let children: [TopologyNode]
    init(_ title: String, _ children: [TopologyNode] = []) { self.title = title; self.children = children }

    static func tree(_ snapshot: Row) -> [TopologyNode] {
        let groups = snapshot.rows("groups").map { group -> TopologyNode in
            let facts = ["roles", "ports"].flatMap { key in (group.object(key) ?? [:]).sorted { $0.key < $1.key }.map { TopologyNode("\($0.key) · \($0.value)") } }
            let peers = (group["peerGroups"] as? [String] ?? []).joined(separator: ", ")
            return TopologyNode("\(group.text("id") ?? "") · \(group.text("storeProtocol") ?? "-")", facts + [TopologyNode(L("Peer groups", "Partnergruppen") + " · " + peers)])
        }
        let workers = snapshot.rows("workers").map { worker -> TopologyNode in
            let interfaces = worker.rows("interfaces").map { adapter in
                TopologyNode("\(adapter.text("name") ?? "-") · \(adapter.text("address") ?? "")\(adapter.number("prefix").map { "/\($0)" } ?? "") · \(adapter.text("scope") ?? "-")")
            }
            return TopologyNode("\(worker.text("id") ?? "") · \(worker.text("platform") ?? "-") · \(worker.text("workerState") ?? L("Unknown", "Unbekannt"))", [
                TopologyNode(L("Addresses", "Adressen") + " · " + ((worker["addresses"] as? [String]) ?? []).joined(separator: ", "), interfaces),
                TopologyNode(L("Addresses observed", "Adressen beobachtet") + " · " + Presentation.time(worker.number("addressObservedAtMs"))),
                TopologyNode("SSH · \(worker.number("sshPort").map(String.init) ?? L("Unknown port", "Unbekannter Port")) · \(worker.text("reach") ?? "-")"),
                TopologyNode(L("Replica observed", "Replikat beobachtet") + " · " + Presentation.time(worker.number("replicaAtMs"))),
                TopologyNode(L("Worker stage", "Worker-Phase") + " · \(worker.text("workerStage") ?? "-") · " + Presentation.time(worker.number("workerAtMs"))),
            ])
        }
        let scope = L("Observed workers", "Beobachtete Worker") + " · " + (snapshot.text("group") ?? "-") + " · " + L("observer", "Beobachter") + " " + (snapshot.text("observer") ?? "-")
        return [TopologyNode(L("Declared groups", "Konfigurierte Gruppen"), groups), TopologyNode(scope, workers)]
    }
}

/// 🖥️ The menu bar item and its keyboard-accessible activity window; every view is read from the worker status service, nothing from the worktree.
@MainActor
final class StatusController: NSObject, NSApplicationDelegate, NSTableViewDataSource, NSTableViewDelegate, NSOutlineViewDataSource, NSOutlineViewDelegate, NSSearchFieldDelegate, NSWindowDelegate {
    private let item = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
    private let menu = NSMenu()
    private let header = NSMenuItem()
    private let meshItem = NSMenuItem()
    private let replicaItem = NSMenuItem()
    private let buildItem = NSMenuItem()
    private let freshnessItem = NSMenuItem()
    private let machineItem = NSMenuItem()
    private let dashboard = DashboardMenu()
    private let machines = MachinesPane()
    private let storage = StoragePane()
    private let accounts = AccountsPane()
    private var machinesTimer: Timer?
    private var window: NSWindow?
    private let table = NSTableView()
    private let transcript = NSTextView()
    private let summary = NSTextField(labelWithString: "")
    private let search = NSSearchField()
    private let outcome = NSPopUpButton()
    private let outline = NSOutlineView()
    private let topologyStatus = NSTextField(labelWithString: "")
    private let refreshButton = NSButton()
    private let cancelButton = NSButton()
    private var rows: [Row] = []
    private var snapshot: Row?
    private var receivedAt: Date?
    private var topology: [TopologyNode] = []
    private var watch: ServiceConnection?
    private var topologyRead: ServiceConnection?
    private var generation = 0
    private var selected: String?

    func applicationDidFinishLaunching(_ notification: Notification) {
        header.isEnabled = false
        for entry in [meshItem, replicaItem, buildItem, freshnessItem, machineItem] { entry.isEnabled = false }
        menu.addItem(header)
        menu.addItem(meshItem)
        menu.addItem(replicaItem)
        menu.addItem(buildItem)
        menu.addItem(machineItem)
        menu.addItem(freshnessItem)
        menu.addItem(.separator())
        for entry in [NSMenuItem(title: L("Open activity", "Aktivität öffnen"), action: #selector(open), keyEquivalent: "o"), NSMenuItem(title: L("Quit status icon", "Statussymbol beenden"), action: #selector(quit), keyEquivalent: "q")] {
            entry.target = self
            menu.addItem(entry)
        }
        dashboard.insert(into: menu, at: menu.items.count - 2)
        menu.delegate = dashboard
        item.menu = menu
        item.button?.setAccessibilityLabel(L("Semio worker status", "Semio-Workerstatus"))
        machineItem.title = L("This machine · measuring…", "Diese Maschine · wird gemessen…")
        machines.changed = { [weak self] _ in self?.renderMachine() }
        machines.read()
        machinesTimer = Timer.scheduledTimer(withTimeInterval: 30, repeats: true) { [weak self] _ in MainActor.assumeIsolated { self?.machines.read() } }
        render()
        startWatch()
        if NSApp.isActive && window == nil { NSApp.deactivate() }
    }

    private func startWatch() {
        generation += 1
        let current = generation
        watch?.cancel()
        let connection = ServiceConnection()
        watch = connection
        var request: Row = ["op": "watch", "limit": 2000]
        var filter: Row = [:]
        if !search.stringValue.isEmpty { filter["text"] = search.stringValue }
        if let state = outcome.selectedItem?.representedObject as? String { filter["state"] = state }
        if !filter.isEmpty { request["filter"] = filter }
        Thread.detachNewThread { [weak self] in
            do {
                try connection.run(request, timeoutSeconds: 30) { answer in
                    DispatchQueue.main.async { self?.receive(answer, generation: current) }
                    return false
                }
            } catch {}
            DispatchQueue.main.async {
                guard let self, self.generation == current else { return }
                self.render()
                DispatchQueue.main.asyncAfter(deadline: .now() + 5) { if self.generation == current { self.startWatch() } }
            }
        }
    }

    private func receive(_ answer: Row, generation current: Int) {
        guard current == generation, answer.flag("ok") == true, let value = answer.object("value") else { return }
        snapshot = value
        receivedAt = Date()
        rows = value.rows("activity")
        render()
    }

    private func renderMachine() {
        guard let origin = snapshot?.text("origin"), let row = machines.latest?.rows("machines").first(where: { $0.text("origin") == origin }) else { return }
        machineItem.title = L("This machine", "Diese Maschine") + " · " + Measure.watts(row.object("power")) + " · CPU " + Measure.cpu(row.object("cpu")) + " · " + Measure.memory(row.object("memory"))
    }

    private func render() {
        let components = snapshot?.object("components") ?? [:]
        let origin = snapshot?.text("origin") ?? "-"
        let fresh = receivedAt.map { Date().timeIntervalSince($0) < 15 } ?? false
        header.title = "Semio · \(origin)"
        meshItem.title = L("Fleet SSH listener", "Fleet-SSH-Listener") + " · " + Presentation.state(components.object("mesh")?.text("state")) + (components.object("mesh")?.number("port").map { " · TCP \($0)" } ?? "")
        replicaItem.title = L("Replica daemon", "Replikatdienst") + " · " + Presentation.state(components.object("replica")?.text("state"))
        buildItem.title = L("Build agent", "Build-Agent") + " · " + Presentation.state(components.object("buildAgent")?.text("state"))
        freshnessItem.title = fresh ? L("Worker service connected", "Worker-Dienst verbunden")
            : L("Worker service unavailable", "Worker-Dienst nicht verfügbar") + (receivedAt.map { " · " + L("data from", "Daten von") + " " + DateFormatter.localizedString(from: $0, dateStyle: .none, timeStyle: .medium) } ?? "")
        let active = snapshot?.number("active") ?? 0
        let symbol = !fresh || snapshot.map(Presentation.warning) ?? true ? "exclamationmark.triangle" : active > 0 ? "arrow.triangle.2.circlepath" : "checkmark.circle"
        item.button?.image = NSImage(systemSymbolName: symbol, accessibilityDescription: L("Semio worker status", "Semio-Workerstatus"))
        item.button?.toolTip = L("Semio worker", "Semio-Worker") + " · \(origin)" + (active > 0 ? " · \(active) " + L("peer commands", "Peer-Befehle") : "")
        summary.stringValue = [header.title, meshItem.title, replicaItem.title, buildItem.title, freshnessItem.title, "\(snapshot?.number("total") ?? 0) " + L("commands", "Befehle")].joined(separator: " · ")
        guard window?.isVisible == true else { return }
        table.reloadData()
        if let selected, let index = rows.firstIndex(where: { $0.text("id") == selected }) { table.selectRowIndexes([index], byExtendingSelection: false) }
    }

    @objc private func open() {
        if window == nil { window = makeWindow() }
        NSApp.activate(ignoringOtherApps: true)
        window?.makeKeyAndOrderFront(nil)
        window?.makeFirstResponder(table)
        render()
    }

    @objc private func quit() {
        watch?.cancel()
        topologyRead?.cancel()
        exit(0)
    }

    private func column(_ identifier: String, _ title: String, _ width: CGFloat) -> NSTableColumn {
        let column = NSTableColumn(identifier: NSUserInterfaceItemIdentifier(identifier))
        column.title = title
        column.width = width
        return column
    }

    private func button(_ title: String, _ action: Selector, _ target: NSButton? = nil) -> NSButton {
        let button = target ?? NSButton()
        button.title = title
        button.bezelStyle = .rounded
        button.target = self
        button.action = action
        return button
    }

    private func makeWindow() -> NSWindow {
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 900, height: 560), styleMask: [.titled, .closable, .resizable, .miniaturizable], backing: .buffered, defer: false)
        window.title = L("Semio Worker Activity", "Semio-Workeraktivität")
        window.isReleasedWhenClosed = false
        window.delegate = self
        window.minSize = NSSize(width: 520, height: 320)
        for entry in [column("time", L("Local time", "Ortszeit"), 170), column("peer", L("Requesting machine", "Anfragender Rechner"), 140), column("verb", L("Command", "Befehl"), 130),
                      column("state", L("Status", "Status"), 110), column("duration", L("Duration", "Dauer"), 90), column("exit", L("Exit", "Exitcode"), 60)] { table.addTableColumn(entry) }
        table.dataSource = self
        table.delegate = self
        table.usesAlternatingRowBackgroundColors = true
        table.setAccessibilityLabel(L("Commands requested by fleet peers", "Von Fleet-Peers angeforderte Befehle"))
        let tableScroll = NSScrollView()
        tableScroll.documentView = table
        tableScroll.hasVerticalScroller = true
        transcript.isEditable = false
        transcript.font = .monospacedSystemFont(ofSize: 11, weight: .regular)
        transcript.setAccessibilityLabel(L("Command transcript", "Befehlsprotokoll"))
        let transcriptScroll = NSScrollView()
        transcriptScroll.documentView = transcript
        transcriptScroll.hasVerticalScroller = true
        transcriptScroll.hasHorizontalScroller = true
        transcript.autoresizingMask = [.width]
        let split = NSSplitView()
        split.isVertical = false
        split.addArrangedSubview(tableScroll)
        split.addArrangedSubview(transcriptScroll)
        search.placeholderString = L("Search origin, command or output", "Ursprung, Befehl oder Ausgabe suchen")
        search.delegate = self
        search.sendsWholeSearchString = true
        search.target = self
        search.action = #selector(filterChanged)
        search.setAccessibilityLabel(search.placeholderString)
        outcome.addItem(withTitle: L("All outcomes", "Alle Ergebnisse"))
        for state in ["running", "succeeded", "failed", "refused", "interrupted"] {
            outcome.addItem(withTitle: Presentation.state(state))
            outcome.lastItem?.representedObject = state
        }
        outcome.target = self
        outcome.action = #selector(filterChanged)
        outcome.setAccessibilityLabel(L("Outcome", "Ergebnis"))
        let filters = NSStackView(views: [search, outcome, button(L("Export transcript…", "Protokoll exportieren…"), #selector(exportTranscript))])
        summary.lineBreakMode = .byTruncatingTail
        summary.setAccessibilityLabel(L("Worker status", "Workerstatus"))
        let history = NSStackView(views: [filters, split])
        history.orientation = .vertical
        history.alignment = .leading
        history.edgeInsets = NSEdgeInsets(top: 8, left: 8, bottom: 8, right: 8)
        for view in [filters, split] { view.translatesAutoresizingMaskIntoConstraints = false; view.widthAnchor.constraint(equalTo: history.widthAnchor, constant: -16).isActive = true }
        let topologyColumn = NSTableColumn(identifier: NSUserInterfaceItemIdentifier("node"))
        topologyColumn.title = L("Topology", "Topologie")
        outline.addTableColumn(topologyColumn)
        outline.outlineTableColumn = topologyColumn
        outline.dataSource = self
        outline.delegate = self
        outline.headerView = nil
        outline.setAccessibilityLabel(L("Topology", "Topologie"))
        let outlineScroll = NSScrollView()
        outlineScroll.documentView = outline
        outlineScroll.hasVerticalScroller = true
        cancelButton.isEnabled = false
        let topologyBar = NSStackView(views: [button(L("Refresh", "Aktualisieren"), #selector(readTopology), refreshButton), button(L("Cancel", "Abbrechen"), #selector(cancelTopology), cancelButton), topologyStatus])
        let topologyView = NSStackView(views: [topologyBar, outlineScroll])
        topologyView.orientation = .vertical
        topologyView.alignment = .leading
        topologyView.edgeInsets = NSEdgeInsets(top: 8, left: 8, bottom: 8, right: 8)
        outlineScroll.translatesAutoresizingMaskIntoConstraints = false
        outlineScroll.widthAnchor.constraint(equalTo: topologyView.widthAnchor, constant: -16).isActive = true
        let tabs = NSTabView()
        let historyTab = NSTabViewItem(identifier: "history")
        historyTab.label = L("Command history", "Befehlsverlauf")
        historyTab.view = history
        let topologyTab = NSTabViewItem(identifier: "topology")
        topologyTab.label = L("Topology", "Topologie")
        topologyTab.view = topologyView
        let machinesTab = NSTabViewItem(identifier: "machines")
        machinesTab.label = L("Machines", "Maschinen")
        machinesTab.view = machines.view
        let storageTab = NSTabViewItem(identifier: "storage")
        storageTab.label = L("Storage", "Speicher")
        storageTab.view = storage.view
        tabs.addTabViewItem(historyTab)
        tabs.addTabViewItem(machinesTab)
        tabs.addTabViewItem(storageTab)
        let accountsTab = NSTabViewItem(identifier: "accounts")
        accountsTab.label = L("Tool accounts", "Werkzeugkonten")
        accountsTab.view = accounts.view
        tabs.addTabViewItem(accountsTab)
        tabs.addTabViewItem(topologyTab)
        storage.read()
        accounts.read()
        let content = NSStackView(views: [summary, tabs])
        content.orientation = .vertical
        content.alignment = .leading
        content.edgeInsets = NSEdgeInsets(top: 10, left: 10, bottom: 10, right: 10)
        tabs.translatesAutoresizingMaskIntoConstraints = false
        tabs.widthAnchor.constraint(equalTo: content.widthAnchor, constant: -20).isActive = true
        window.contentView = content
        window.center()
        readTopology()
        return window
    }

    func windowWillClose(_ notification: Notification) { cancelTopology(); accounts.forget() }

    func controlTextDidChange(_ notification: Notification) {
        NSObject.cancelPreviousPerformRequests(withTarget: self, selector: #selector(filterChanged), object: nil)
        perform(#selector(filterChanged), with: nil, afterDelay: 0.4)
    }

    @objc private func filterChanged() { startWatch() }

    func numberOfRows(in tableView: NSTableView) -> Int { rows.count }

    func tableView(_ tableView: NSTableView, viewFor tableColumn: NSTableColumn?, row index: Int) -> NSView? {
        let row = rows[index]
        let value: String
        switch tableColumn?.identifier.rawValue {
        case "time": value = Presentation.time(row.number("atMs"))
        case "peer": value = row.text("peer") ?? ""
        case "verb": value = row.text("verb") ?? L("(rejected input)", "(abgelehnte Eingabe)")
        case "state": value = Presentation.state(row.text("state"))
        case "duration": value = row.number("durationMs").map { "\($0) ms" } ?? ""
        default: value = row.number("exitCode").map(String.init) ?? ""
        }
        let cell = NSTextField(labelWithString: value)
        cell.lineBreakMode = .byTruncatingTail
        return cell
    }

    func tableViewSelectionDidChange(_ notification: Notification) {
        guard table.selectedRow >= 0, table.selectedRow < rows.count else { selected = nil; transcript.string = ""; return }
        let row = rows[table.selectedRow]
        selected = row.text("id")
        guard let id = row.text("id"), row.text("capture") == "present" else {
            transcript.string = L("No transcript is available for this entry.", "Für diesen Eintrag ist kein Protokoll verfügbar.")
            return
        }
        Thread.detachNewThread { [weak self] in
            let answer = try? ServiceConnection.request(["op": "transcript", "id": id, "purpose": "view"])
            DispatchQueue.main.async {
                guard let self, self.selected == id else { return }
                self.transcript.string = answer?.object("value").map(Presentation.transcript) ?? L("The transcript could not be read.", "Das Protokoll konnte nicht gelesen werden.")
            }
        }
    }

    @objc private func exportTranscript() {
        guard let id = selected, let window else { return }
        let panel = NSSavePanel()
        panel.nameFieldStringValue = "\(id).json"
        panel.beginSheetModal(for: window) { response in
            guard response == .OK, let target = panel.url else { return }
            Thread.detachNewThread {
                let answer = try? ServiceConnection.request(["op": "transcript", "id": id, "purpose": "export"])
                let data = answer?.object("value").flatMap { try? JSONSerialization.data(withJSONObject: $0, options: [.prettyPrinted, .sortedKeys]) }
                let written = (try? data?.write(to: target, options: .atomic)) != nil
                DispatchQueue.main.async { if !written { NSSound.beep() } }
            }
        }
    }

    @objc private func readTopology() {
        guard topologyRead == nil else { return }
        let connection = ServiceConnection()
        topologyRead = connection
        refreshButton.isEnabled = false
        cancelButton.isEnabled = true
        topologyStatus.stringValue = L("Reading fleet observations…", "Fleet-Beobachtungen werden gelesen…")
        Thread.detachNewThread { [weak self] in
            let answer = try? { () throws -> Row in var result: Row = [:]; try connection.run(["op": "topology"], timeoutSeconds: 20) { result = $0; return true }; return result }()
            DispatchQueue.main.async {
                guard let self else { return }
                let cancelled = self.topologyRead !== connection
                self.topologyRead = nil
                self.refreshButton.isEnabled = true
                self.cancelButton.isEnabled = false
                if cancelled { self.topologyStatus.stringValue = L("Cancelled", "Abgebrochen"); return }
                guard let value = answer?.object("value") else {
                    self.topologyStatus.stringValue = L("Topology unavailable. Previous view retained.", "Topologie nicht verfügbar. Vorherige Ansicht beibehalten.")
                    return
                }
                let available = value.flag("storeAvailable") == true
                if available || self.topology.isEmpty { self.topology = TopologyNode.tree(value); self.outline.reloadData(); self.outline.expandItem(nil, expandChildren: false); for node in self.topology { self.outline.expandItem(node) } }
                let observed = Presentation.time(value.number("observedAtMs"))
                self.topologyStatus.stringValue = (!available ? L("Store unavailable. Declared groups only.", "Speicher nicht verfügbar. Nur konfigurierte Gruppen.")
                    : value.flag("partial") == true ? L("Some store reads timed out. Showing available observations.", "Zeitüberschreitung beim Lesen. Verfügbare Beobachtungen werden angezeigt.")
                    : L("Observed from this worker’s store", "Aus dem Speicher dieses Workers beobachtet")) + " · " + observed
            }
        }
    }

    @objc private func cancelTopology() {
        let connection = topologyRead
        topologyRead = nil
        connection?.cancel()
    }

    func outlineView(_ outlineView: NSOutlineView, numberOfChildrenOfItem item: Any?) -> Int { (item as? TopologyNode)?.children.count ?? topology.count }
    func outlineView(_ outlineView: NSOutlineView, child index: Int, ofItem item: Any?) -> Any { (item as? TopologyNode)?.children[index] ?? topology[index] }
    func outlineView(_ outlineView: NSOutlineView, isItemExpandable item: Any) -> Bool { !((item as? TopologyNode)?.children.isEmpty ?? true) }
    func outlineView(_ outlineView: NSOutlineView, viewFor tableColumn: NSTableColumn?, item: Any) -> NSView? {
        NSTextField(labelWithString: (item as? TopologyNode)?.title ?? "")
    }
}

/// 🧪 Decodes the shared fixture `🧪️status.json` with the same rules the window uses and checks its expectations.
func selfTest(_ path: String) -> Int32 {
    guard let data = FileManager.default.contents(atPath: path), let fixture = (try? JSONSerialization.jsonObject(with: data)) as? Row,
          let snapshot = fixture.object("snapshot"), let record = fixture.object("transcript"), let expected = fixture.object("expected") else { return 1 }
    let states = snapshot.rows("activity").map { $0.text("state") ?? "" }
    let checks = [
        states == (expected["states"] as? [String] ?? []),
        Int64(states.count) == expected.number("rows"),
        Int64(states.filter { $0 == "running" }.count) == expected.number("running"),
        Presentation.warning(snapshot) == expected.flag("warning"),
        Int64((record.text("stdout") ?? "").utf8.count) == expected.number("stdoutBytes"),
        Presentation.transcript(record).contains(record.text("stdout") ?? "\u{1}"),
        TopologyNode.tree(["groups": [["id": "g1", "roles": ["cache": "g1-server"], "ports": [:], "peerGroups": ["g2"], "storeProtocol": "nfs"]], "workers": []]).count == 2,
        AccountsPane.state(["supported": true, "installed": true, "signedIn": false]) == L("Sign in", "Anmelden"),
        AccountsPane.state(["supported": true, "installed": false]) == L("Not installed", "Nicht installiert"),
        DashboardState.selfTest(URL(fileURLWithPath: path).deletingLastPathComponent().appendingPathComponent("🎛️dashboard/🧪️dashboard.json").path),
        AccountsPane.rows(["catalog": [["id": "codex-cli", "name": "Codex CLI"]], "accounts": ["tools": [["id": "codex-cli", "signedIn": true]]]]).first?.flag("signedIn") == true,
    ]
    return checks.allSatisfy { $0 } ? 0 : 1
}
