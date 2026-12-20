import AppKit

/// 🔐 The tab of the AI coding tools of this machine (`🧬️accounts.json`): installed version, sign-in state, plan and fingerprint per tool, and where to sign in. The email of one tool is asked from the service only when the person presses "Show email", shown in this window alone and dropped on every refresh, selection change and close; it is never written or logged.
final class AccountsPane: NSObject {
    let view: NSView
    private let status = NSTextField(labelWithString: "")
    private let email = NSTextField(labelWithString: "")
    private let reveal = NSButton()
    private var reading: ServiceConnection?
    private let pane = TablePane(columns: [
        ("tool", L("Tool", "Werkzeug"), 150), ("version", L("Version", "Version"), 130), ("state", L("Sign-in", "Anmeldung"), 120),
        ("plan", L("Plan", "Tarif"), 70), ("fingerprint", L("Account fingerprint", "Konto-Fingerabdruck"), 120), ("login", L("Where to sign in", "Wo anmelden"), 360),
    ], label: L("AI coding tools of this machine", "KI-Programmierwerkzeuge dieser Maschine")) { row, column in
        switch column {
        case "tool": return row.text("name") ?? row.text("id") ?? ""
        case "version": return row.text("version") ?? "–"
        case "state": return AccountsPane.state(row)
        case "plan": return row.text("plan") ?? "–"
        case "fingerprint": return row.text("fingerprint") ?? "–"
        default: return row.flag("signedIn") == true || row.flag("supported") == false ? "–" : Measure.text(row.object("login"))
        }
    }

    /// 🏷 The sign-in state of one tool row in the language of the app.
    static func state(_ row: Row) -> String {
        if row.flag("supported") == false { return L("Not available", "Nicht verfügbar") }
        if row.flag("installed") != true { return L("Not installed", "Nicht installiert") }
        switch row.flag("signedIn") {
        case true?: return L("Signed in", "Angemeldet")
        case false?: return L("Sign in", "Anmelden")
        default: return L("Unknown", "Unbekannt")
        }
    }

    /// 🧩 Joins the catalog (name, where to sign in) with the tool rows of the record by id, in catalog order.
    static func rows(_ value: Row) -> [Row] {
        let tools = Dictionary(uniqueKeysWithValues: (value.object("accounts")?.rows("tools") ?? []).compactMap { row in row.text("id").map { ($0, row) } })
        return value.rows("catalog").map { entry in entry.merging(tools[entry.text("id") ?? ""] ?? [:]) { _, tool in tool } }
    }

    override init() {
        let refresh = NSButton(title: L("Refresh", "Aktualisieren"), target: nil, action: nil)
        reveal.title = L("Show email", "E-Mail anzeigen")
        reveal.bezelStyle = .rounded
        reveal.isEnabled = false
        reveal.setAccessibilityLabel(L("Show the email of the selected tool in this window only", "E-Mail des gewählten Werkzeugs nur in diesem Fenster anzeigen"))
        email.isSelectable = true
        email.setAccessibilityLabel(L("Email of the selected tool", "E-Mail des gewählten Werkzeugs"))
        let bar = NSStackView(views: [refresh, status])
        let actions = NSStackView(views: [reveal, email])
        let stack = NSStackView(views: [bar, pane.scroll, actions])
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.edgeInsets = NSEdgeInsets(top: 8, left: 8, bottom: 8, right: 8)
        pane.scroll.translatesAutoresizingMaskIntoConstraints = false
        view = stack
        super.init()
        pane.scroll.widthAnchor.constraint(equalTo: stack.widthAnchor, constant: -16).isActive = true
        pane.selectionChanged = { [weak self] in MainActor.assumeIsolated { guard let self else { return }; self.email.stringValue = ""; self.reveal.isEnabled = self.selected?.flag("signedIn") != false && self.selected?.flag("installed") == true } }
        for (button, action) in [(refresh, #selector(read)), (reveal, #selector(show))] { button.target = self; button.action = action }
    }

    private var selected: Row? { pane.table.selectedRow >= 0 && pane.table.selectedRow < pane.rows.count ? pane.rows[pane.table.selectedRow] : nil }

    @objc func read() {
        reading?.cancel()
        email.stringValue = ""
        status.stringValue = L("Reading the tools of this machine…", "Werkzeuge dieser Maschine werden gelesen…")
        Thread.detachNewThread { [weak self] in
            let answer = try? ServiceConnection.request(["op": "accounts"], timeoutSeconds: 90)
            DispatchQueue.main.async {
                guard let self else { return }
                guard let value = answer?.object("value") else { self.status.stringValue = L("Tool accounts unavailable.", "Werkzeugkonten nicht verfügbar."); return }
                self.pane.rows = AccountsPane.rows(value)
                self.pane.table.reloadData()
                let missing = self.pane.rows.filter { $0.flag("supported") == true && ($0.flag("installed") != true || $0.flag("signedIn") == false) }.count
                self.status.stringValue = L("Read", "Gelesen") + " " + Presentation.time(value.object("accounts")?.number("atMs")) + " · " + (missing == 0 ? L("every tool is ready", "jedes Werkzeug ist bereit") : "\(missing) " + L("need a step", "brauchen einen Schritt"))
            }
        }
    }

    @objc private func show() {
        guard let id = selected?.text("id") else { return }
        email.stringValue = L("Reading…", "Wird gelesen…")
        Thread.detachNewThread { [weak self] in
            let answer = try? ServiceConnection.request(["op": "account-reveal", "target": id], timeoutSeconds: 60)
            DispatchQueue.main.async {
                guard let self, self.selected?.text("id") == id else { return }
                self.email.stringValue = answer?.object("value")?.text("email") ?? L("The tool's local config holds no email", "Die lokale Konfiguration des Werkzeugs enthält keine E-Mail")
            }
        }
    }

    /// 🧹 Drops the shown email, so it lives no longer than the window shows it.
    func forget() { email.stringValue = "" }
}
