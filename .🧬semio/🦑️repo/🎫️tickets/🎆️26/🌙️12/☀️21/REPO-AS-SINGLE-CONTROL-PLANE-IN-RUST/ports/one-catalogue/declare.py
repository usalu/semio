# 📇️ Writes the declaration of the domain commands: root.json and flags.json of the command tree.
# Run from the repository root: python3 -I <this file> <output directory>
import json, sys, pathlib

TREE = pathlib.Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🌳️command-tree")
current = json.loads((TREE / "root.json").read_text())

def L(en, de): return {"en": en, "de": de}

def flag(kind):
    def make(name, en, de, **extra):
        return {"name": name, "type": kind, "usage": L(en, de), **extra}
    return make
T, B, I, TS, IS = flag("text"), flag("bool"), flag("int"), flag("texts"), flag("ints")

def A(name, required=False, variadic=False):
    out = {"name": name}
    if required: out["required"] = True
    if variadic: out["variadic"] = True
    return out
ANY = [A("words", variadic=True)]

READ, WRITE = ["reads"], ["reads", "writes"]
DELETE = ["reads", "writes", "deletes"]
def remote(effects): return effects + ["remote"]
def person(effects): return effects + ["person"]

def derived(omit=None, bind=None):
    out = {}
    if omit: out["omit"] = omit
    if bind: out["bind"] = bind
    return {"derived": out}
def tool(name): return {"tool": name}
def no(en, de): return {"excluded": L(en, de)}

def cmd(effects=READ, mcp=None, args=None, flags=None, sets=None, vocabulary=None, raw=False, aliases=None):
    out = {}
    if args: out["arguments"] = args
    if flags: out["flags"] = flags
    if sets: out["flagSets"] = sets
    if vocabulary: out["vocabulary"] = vocabulary
    if aliases: out["aliases"] = aliases
    if raw: out["raw"] = True
    out["effects"] = effects
    out["mcp"] = mcp if mcp is not None else derived()
    return out

def group(flags=None): return {}

def ymd():
    return [I("year", "Ticket year", "Jahr des Tickets"), I("month", "Ticket month", "Monat des Tickets"), I("day", "Ticket day", "Tag des Tickets"), T("slug", "Ticket slug", "Kurzname des Tickets")]
NOMGMT = lambda: B("no-management", "Skip management provider operations", "Management-Anbieter nicht ansprechen", effects=[])
EFFORT = lambda: T("effort", "LLM reasoning effort (low, medium, high, max)", "Denkaufwand des Modells (low, medium, high, max)")
LLM = lambda: T("llm", "LLM", "Modell")
CLIENT = lambda: T("client", "Client", "Agent-Client")
TEXT = lambda name, en, de: T(name, en, de)

WORKSPACE = lambda: no("Starts a workspace program that writes to the terminal of the server; agents run it through the run tool on the owning target.", "Startet ein Workspace-Programm, das auf das Terminal des Servers schreibt; Agenten führen es über das Werkzeug run am zuständigen Target aus.")
ARCHIVIST = lambda: no("Commits, tags and pushes belong to the single archivist and act for a person.", "Commits, Tags und Pushes gehören dem einen Archivar und handeln für eine Person.")
SYNC = lambda: no("Starts, stops or switches the synchronisation or rewrites the shared store; a person decides that.", "Startet, stoppt oder schaltet die Synchronisation oder schreibt den geteilten Speicher um; das entscheidet eine Person.")
MASS = lambda: no("Rewrites the tracker at once (closes issues, removes labels and milestones); a person decides that.", "Schreibt den Tracker auf einmal um (schließt Issues, entfernt Labels und Meilensteine); das entscheidet eine Person.")
MEMBERS = lambda: no("Who belongs to the project is decided by people.", "Wer zum Projekt gehört, entscheiden Menschen.")
CONFIRM = lambda: T("confirm", "Confirm exactly the listed files (count:digest from the refusal)", "Genau die aufgelisteten Dateien bestätigen (Anzahl:Prüfsumme aus der Ablehnung)")
APPROVAL = lambda: no("Approves a mass change on a person's behalf.", "Genehmigt eine Massenänderung im Namen einer Person.")

def blocker_identity():
    return [T("client", "Agent client", "Agent-Client"), T("llm", "Model", "Modell"), T("agent", "Acting agent (default: the agent session)", "Handelnder Agent (Standard: die Agenten-Sitzung)"), T("ticket", "Ticket YY/MM/DD/SLUG (default: SEMIO_TICKET_DIR)", "Ticket YY/MM/DD/SLUG (Standard: SEMIO_TICKET_DIR)")]
def closed(name, en, de, vocabulary): return T(name, en, de, values=vocabulary)

SEVERITY = "blockers:severity"
def paths(): return [T("path", "Folder path", "Ordnerpfad")]
def src_dst(): return [T("source", "Source path", "Quellpfad"), T("target", "Target path", "Zielpfad")]
ST = ["stream"]
def lang(): return T("language", "Output language (en or de)", "Ausgabesprache (en oder de)", values=["en", "de"])
def worktree(): return T("worktree", "Checkout to act on", "Zu bearbeitender Checkout")
def store(): return T("store", "Shared store directory", "Verzeichnis des geteilten Speichers")
def js(): return B("json", "Print JSON", "JSON ausgeben")
def dry(): return B("dry-run", "Plan only; change nothing", "Nur planen, nichts ändern")

C = {
"completion": cmd(mcp=no("Prints a script for the shell of a person.", "Gibt ein Skript für die Shell einer Person aus."), args=[A("shell", True)]),
"mcp": cmd(person(remote(WRITE)), no("This is the MCP server itself.", "Das ist der MCP-Server selbst."), args=[A("kind")], flags=[B("dry-run", "Initialize and exit without starting the server", "Initialisieren und ohne Serverstart enden")]),
"graphql": cmd(remote(DELETE), no("An arbitrary document can change anything; each operation has its own typed tool.", "Ein beliebiges Dokument kann alles ändern; jede Operation hat ein eigenes typisiertes Werkzeug."), args=[A("query")], flags=[T("query", "Query document", "Abfragedokument"), T("vars", "Variables as a JSON object", "Variablen als JSON-Objekt", short="v")]),
"test": cmd(WRITE, tool("test"), args=[A("selectors", variadic=True)]),
"ticket change": cmd(remote(WRITE), args=[A("path", True)], flags=[T("parent", "New parent ticket slug", "Neues übergeordnetes Ticket"), T("title", "New title", "Neuer Titel"), T("prompt", "New prompt", "Neuer Auftrag"), T("goal", "New goal ID", "Neue Ziel-ID"), EFFORT(), NOMGMT()], vocabulary=["llm", "effort", "client"]),
"ticket open": cmd(remote(WRITE), tool("ticket_open"), args=ANY, flags=[T("emoji", "Ticket emoji", "Emoji des Tickets"), T("title", "Ticket title", "Titel des Tickets"), T("prompt", "Ticket prompt", "Auftrag des Tickets"), LLM(), EFFORT(), CLIENT(), B("no-issue", "Skip management provider issue", "Kein Issue beim Management-Anbieter anlegen"), T("draft", "Draft ID", "Entwurfs-ID"), T("goal", "Goal ID", "Ziel-ID"), NOMGMT(), T("parent", "Parent ticket slug", "Übergeordnetes Ticket"), T("issue", "Link to existing GitHub issue URL instead of creating new one", "Vorhandenes GitHub-Issue verknüpfen statt ein neues anzulegen")], vocabulary=["llm", "effort", "client"]),
"ticket close": cmd(remote(WRITE), tool("ticket_close"), args=ANY, flags=[B("all", "Close all open tickets", "Alle offenen Tickets schließen"), *ymd(), NOMGMT(), T("summary", "Summary", "Zusammenfassung"), TS("files", "Files", "Dateien"), T("title", "Title", "Titel")]),
"ticket reopen": cmd(remote(WRITE), tool("ticket_reopen"), args=ANY, flags=[NOMGMT(), *ymd(), T("prompt", "Prompt", "Auftrag"), LLM(), EFFORT(), CLIENT(), T("title", "Title", "Titel"), T("draft", "Draft ID", "Entwurfs-ID"), T("goal", "Goal ID", "Ziel-ID"), T("parent", "Parent ticket slug", "Übergeordnetes Ticket")], vocabulary=["llm", "effort", "client"]),
"ticket purge-artifacts": cmd(READ, derived(omit=["apply"]), args=[A("path", variadic=True)], flags=[B("apply", "Remove the planned output instead of only printing the plan", "Geplante Ausgaben entfernen statt nur den Plan auszugeben", effects=["writes", "deletes"])]),
"ticket list": cmd(flags=[T("status", "Filter by status (open or closed)", "Nach Status filtern (open oder closed)", values=["open", "closed"]), I("year", "Ticket year", "Jahr des Tickets"), I("month", "Ticket month", "Monat des Tickets"), I("day", "Ticket day", "Tag des Tickets")]),
"ticket show": cmd(args=[A("path")], flags=ymd()),
"ticket files": cmd(args=[A("path")], flags=ymd()),
"todo create": cmd(WRITE, args=[A("parent"), A("name"), A("description")], flags=[T("parent", "Parent ID", "ID des übergeordneten Elements"), T("name", "Todo name", "Name der Aufgabe"), T("description", "Todo description", "Beschreibung der Aufgabe")]),
"todo change": cmd(WRITE, args=[A("id")], flags=[T("id", "Todo ID", "ID der Aufgabe"), T("name", "New name", "Neuer Name"), T("description", "New description", "Neue Beschreibung")]),
"todo delete": cmd(DELETE, args=[A("id")], flags=[T("id", "Todo ID", "ID der Aufgabe")]),
"todo search": cmd(args=[A("search")]),
"todo watch": cmd(WRITE, no("Records file changes until it is stopped; listings start it where it is needed.", "Zeichnet Dateiänderungen auf, bis es beendet wird; Auflistungen starten es bei Bedarf."), args=ANY),
"todo list": cmd(),
"goal change": cmd(remote(WRITE), args=[A("slug", True)], flags=[T("title", "New title", "Neuer Titel"), T("description", "New description", "Neue Beschreibung"), T("due-date", "New due date (YYYY-MM-DD)", "Neues Fälligkeitsdatum (JJJJ-MM-TT)"), T("parent", "New parent goal ID", "Neue übergeordnete Ziel-ID"), T("llm", "New LLM", "Neues Modell"), EFFORT(), NOMGMT()], vocabulary=["llm", "effort"]),
"goal open": cmd(remote(WRITE), tool("goal_open"), args=ANY, flags=[T("title", "Goal title", "Titel des Ziels"), T("description", "Goal description", "Beschreibung des Ziels"), T("prompt", "Goal prompt", "Auftrag des Ziels"), T("due-date", "Goal due date (e.g., 2026-02-15)", "Fälligkeitsdatum (z. B. 2026-02-15)"), LLM(), EFFORT(), CLIENT(), NOMGMT(), T("parent", "Parent goal ID", "Übergeordnete Ziel-ID"), T("bundle", "Bundle name associated with this goal", "Zum Ziel gehörendes Bundle"), T("milestone", "Link to existing GitHub milestone URL instead of creating new one", "Vorhandenen GitHub-Meilenstein verknüpfen statt einen neuen anzulegen")], vocabulary=["llm", "effort", "client"]),
"goal close": cmd(remote(WRITE), tool("goal_close"), args=[A("id"), A("summary")], flags=[NOMGMT()]),
"goal reopen": cmd(remote(WRITE), tool("goal_reopen"), args=ANY, flags=[NOMGMT(), T("prompt", "Prompt", "Auftrag"), T("title", "New title", "Neuer Titel"), T("description", "New description", "Neue Beschreibung"), T("due-date", "New due date", "Neues Fälligkeitsdatum"), T("parent", "New parent goal", "Neues übergeordnetes Ziel"), LLM(), EFFORT(), CLIENT()], vocabulary=["llm", "effort", "client"]),
"goal list": cmd(),
"goal tree": cmd(),
"blocker report": cmd(WRITE, tool("blocker_report"), args=[A("summary")], flags=blocker_identity()[:4] + [T("summary", "One line: what blocks", "Eine Zeile: was blockiert"), T("severity", "How much it hurt", "Wie sehr es geschadet hat", values="blockers:severity"), T("category", "Where it hurt", "Wo es geschadet hat", values="blockers:category"), T("suggestion", "One line: the long-term fix, not the workaround", "Eine Zeile: die langfristige Lösung, nicht die Umgehung"), T("suggestion-kind", "Kind of the suggested fix", "Art der vorgeschlagenen Lösung", values="blockers:suggestion-kind"), T("scope", "local: this machine or task, fleet: every worker profits", "local: diese Maschine oder Aufgabe, fleet: jeder Worker profitiert", values="blockers:scope"), T("area", "Path or module", "Pfad oder Modul"), T("detail", "Longer description", "Längere Beschreibung"), TS("evidence", "Path or command that shows it (repeatable)", "Pfad oder Befehl, der es zeigt (wiederholbar)"), T("goal", "Goal id", "Ziel-ID")], vocabulary=["llm", "client"]),
"blocker confirm": cmd(WRITE, tool("blocker_confirm"), args=[A("id")], flags=blocker_identity() + [T("note", "What happened this time", "Was diesmal passiert ist")], vocabulary=["llm", "client"]),
"blocker triage": cmd(WRITE, tool("blocker_triage"), args=[A("id")], flags=blocker_identity() + [T("decision", "Coordinator decision", "Entscheidung des Koordinators", values="blockers:decision"), T("priority", "Priority (required for accepted)", "Priorität (für accepted erforderlich)", values="blockers:priority"), T("duplicate-of", "Blocker id this one duplicates", "Blocker-ID, die dieser dupliziert"), T("note", "Why", "Warum")], vocabulary=["llm", "client"]),
"blocker resolve": cmd(WRITE, tool("blocker_resolve"), args=[A("id")], flags=blocker_identity() + [T("resolution", "What fixed it", "Was es behoben hat")], vocabulary=["llm", "client"]),
"blocker list": cmd(READ, tool("blocker_list"), args=ANY, flags=[T("status", "Only this status", "Nur dieser Status", values="blockers:status"), T("category", "Only this category", "Nur diese Kategorie", values="blockers:category"), T("origin", "Only blockers seen on this origin", "Nur auf diesem Ursprung gesehene Blocker"), I("limit", "Maximum number of blockers (0 = unlimited)", "Höchstzahl der Blocker (0 = unbegrenzt)"), B("all", "Include rejected, duplicate and resolved blockers", "Auch abgelehnte, doppelte und gelöste Blocker einbeziehen")]),
"blocker show": cmd(args=[A("id")]),
"contributor add": cmd(person(WRITE), MEMBERS(), args=[A("github"), A("name"), A("email")], flags=[T("github", "GitHub username", "GitHub-Benutzername"), T("name", "Contributor name", "Name der mitwirkenden Person"), TS("email", "Contributor emails", "E-Mail-Adressen")]),
"contributor remove": cmd(person(DELETE), MEMBERS(), args=[A("github")], flags=[T("github", "GitHub username", "GitHub-Benutzername")]),
"contributor list": cmd(),
"folder create": cmd(WRITE, args=[A("path")], flags=paths()),
"folder move": cmd(DELETE, args=[A("source"), A("target")], flags=[*src_dst(), CONFIRM()]),
"folder delete": cmd(DELETE, args=[A("path")], flags=[*paths(), CONFIRM()]),
"folder list": cmd(),
"file create": cmd(WRITE, args=[A("path")], flags=[T("path", "File path", "Dateipfad")]),
"file move": cmd(DELETE, args=[A("source"), A("target")], flags=src_dst()),
"file delete": cmd(DELETE, args=[A("path")], flags=[T("path", "File path", "Dateipfad")]),
"file list": cmd(),
"section create": cmd(WRITE, args=[A("file"), A("name"), A("parent")], flags=[T("file", "File path", "Dateipfad"), T("name", "Section name", "Abschnittsname"), T("parent", "Parent section", "Übergeordneter Abschnitt")]),
"section move": cmd(WRITE, tool("section_move"), args=[A("file"), A("old"), A("new")], flags=[T("file", "File path", "Dateipfad"), T("old", "Old section name", "Alter Abschnittsname"), T("new", "New section name", "Neuer Abschnittsname")]),
"section delete": cmd(DELETE, args=[A("file"), A("name")], flags=[T("file", "File path", "Dateipfad"), T("name", "Section name", "Abschnittsname")]),
"section integrate": cmd(WRITE, tool("file_integrate"), args=[A("source"), A("target_section"), A("target_file"), A("target_parent")], flags=[T("source", "Source file path", "Pfad der Quelldatei"), T("target-section", "Target section name", "Name des Zielabschnitts"), T("target-file", "Target file path", "Pfad der Zieldatei"), T("target-parent", "Target parent section name", "Übergeordneter Abschnitt im Ziel")]),
"section extract": cmd(WRITE, tool("section_extract"), args=[A("source_file"), A("source_section"), A("target_file")], flags=[T("source-file", "Source file path", "Pfad der Quelldatei"), T("source-section", "Source section name", "Name des Quellabschnitts"), T("target-file", "Target file path", "Pfad der Zieldatei")]),
"section list": cmd(args=[A("file")], flags=[T("file", "File path", "Dateipfad")]),
"move": cmd(DELETE, args=[A("source", True), A("target", True)], flags=[CONFIRM()]),
"integrate": cmd(DELETE, args=[A("source"), A("target")], flags=[T("file", "Source file path", "Pfad der Quelldatei"), T("target-file", "Target file path", "Pfad der Zieldatei"), T("target-section", "Target section name", "Name des Zielabschnitts"), T("parent-section", "Parent section name", "Übergeordneter Abschnitt")]),
"extract": cmd(WRITE, args=[A("source"), A("target")], flags=[T("file", "Source file path", "Pfad der Quelldatei"), T("section", "Section name", "Abschnittsname"), T("parent-section", "Parent section name", "Übergeordneter Abschnitt"), T("target-file", "Target file path", "Pfad der Zieldatei")]),
"rename": cmd(DELETE, args=[A("old", True), A("new", True), A("scope")], flags=[CONFIRM()]),
"sync github": cmd(person(remote(DELETE)), MASS(), args=ANY),
"sync management": cmd(person(remote(DELETE)), MASS()),
"search": cmd(args=[A("query")], sets=["tree"]),
"list": cmd(args=[A("query")], flags=[I("limit", "Maximum number of items to output (0 = unlimited)", "Höchstzahl der Ausgaben (0 = unbegrenzt)"), B("sorted", "Collect all results and sort by ID before output", "Alle Ergebnisse sammeln und nach ID sortieren")], sets=["tree"]),
"query": cmd(args=[A("keywords", variadic=True)]),
"tree monorepo": cmd(args=[A("query")], flags=[T("scope", "Restrict the projection to this repository-relative path", "Auf diesen Pfad des Repositorys beschränken")], sets=["tree"]),
"tree goal": cmd(),
"tree statute": cmd(),
"tree territory": cmd(),
"export": cmd(WRITE, args=[A("output")]),
"hook": cmd(WRITE, no("Called by the hooks of agent clients with their payload on standard input.", "Wird von den Hooks der Agent-Clients mit deren Daten auf der Standardeingabe aufgerufen."), args=[A("event", True), A("client")], flags=[T("tool-name", "Tool name for tool-related events", "Werkzeugname bei Werkzeug-Ereignissen"), T("tool-args", "Tool arguments for tool-related events", "Werkzeugargumente bei Werkzeug-Ereignissen"), T("file", "File path for code events", "Dateipfad bei Code-Ereignissen"), T("parent", "Parent agent info for agent events", "Angaben zum übergeordneten Agenten")]),
"mermaid loc-by-technologies-bundles-folders-files": cmd(),
"mermaid loc-by-contributors": cmd(),
"mermaid loc-by-language": cmd(),
"loc": cmd(flags=[B("history", "Per-commit time series; walks --branch without checkout", "Zeitreihe je Commit; durchläuft --branch ohne Checkout"), B("by-contributors", "Break down cumulative line deltas by first author", "Zeilenänderungen nach erster Autorenschaft aufschlüsseln"), T("by-contributor", "Restrict git deltas and history rows to this contributor alias", "Auf diesen Alias einschränken"), T("branch", "With --history: git ref to log", "Mit --history: auszuwertende Git-Referenz", default="@metrics:branch"), TS("languages", "Limits which programming-language buckets are counted", "Begrenzt die gezählten Programmiersprachen", default="@metrics:languages")]),
"technology": cmd(mcp=no("Prints the help of the group; technology_list and technology_tree read.", "Gibt nur die Hilfe der Gruppe aus; technology_list und technology_tree lesen.")),
"technology generate": cmd(WRITE, args=[A("name", True), A("document", True)]),
"technology list": cmd(sets=ST), "technology tree": cmd(sets=ST),
"bundle list": cmd(sets=["stream", "status"]), "bundle tree": cmd(sets=["stream", "status"]),
"analyze": cmd(args=[A("scope")], flags=[T("statute", "List every place of one statute", "Alle Stellen einer Regel auflisten"), I("page", "Page of that list", "Seite dieser Liste", default=1)]),
"entity-emojis": cmd(),
"configure": cmd(person(WRITE), no("Installs git hooks, a persistent change of the machine that a person decides.", "Installiert Git-Hooks, eine dauerhafte Änderung der Maschine, über die eine Person entscheidet."), args=ANY),
"os": cmd(remote(WRITE), WORKSPACE(), args=ANY, raw=True),
"semio": cmd(WRITE, WORKSPACE(), args=ANY, raw=True),
"cpp": cmd(WRITE, WORKSPACE(), args=ANY, raw=True),
"commit": cmd(person(remote(WRITE)), ARCHIVIST(), args=ANY, raw=True),
"micro-commit": cmd(person(remote(WRITE)), ARCHIVIST(), args=ANY, raw=True),
"agents": cmd(person(WRITE), no("Writes AGENTS.md files, which agents must not edit.", "Schreibt AGENTS.md-Dateien, die Agenten nicht ändern dürfen."), args=ANY, raw=True),
"setup": cmd(person(remote(WRITE)), no("Provisions the machine (toolchains, hooks, containers); a person decides that.", "Richtet die Maschine ein (Werkzeugketten, Hooks, Container); das entscheidet eine Person."), args=ANY, raw=True),
"new": cmd(WRITE, WORKSPACE(), args=ANY, raw=True),
"build": cmd(WRITE, WORKSPACE(), args=ANY, raw=True),
"clean": cmd(person(DELETE), no("Deletes files of the shared checkout; a person decides that.", "Löscht Dateien des geteilten Checkouts; das entscheidet eine Person."), args=ANY, raw=True),
"stdio": cmd(WRITE, WORKSPACE(), args=ANY, raw=True),
"examples": cmd(WRITE, WORKSPACE(), args=ANY, raw=True),
"generate": cmd(WRITE, WORKSPACE(), args=ANY, raw=True),
"scale-fixture": cmd(WRITE, WORKSPACE(), args=ANY, raw=True),
"lint": cmd(WRITE, WORKSPACE(), args=ANY, raw=True),
"format": cmd(WRITE, WORKSPACE(), args=ANY, raw=True),
"schema": cmd(WRITE, WORKSPACE(), args=ANY, raw=True),
"publish": cmd(person(remote(WRITE)), no("Publishes outside the machine; a person decides that.", "Veröffentlicht außerhalb der Maschine; das entscheidet eine Person."), args=ANY, raw=True),
"components": cmd(WRITE, WORKSPACE(), args=ANY, raw=True),
"release": cmd(person(remote(WRITE)), no("Releases for everyone; a person decides that.", "Veröffentlicht eine Version für alle; das entscheidet eine Person."), args=ANY, raw=True),
"benchmark": cmd(WRITE, no("Times this machine and writes a report; only meaningful on a machine no agent loads.", "Misst diese Maschine und schreibt einen Bericht; nur auf einer von Agenten unbelasteten Maschine aussagekräftig."), args=ANY, flags=[B("dry-run", "Initialize and exit without running benchmarks", "Nur vorbereiten, keine Messung")]),
"update": cmd(remote(READ), derived(omit=["apply"]), args=[A("target", variadic=True)], flags=[B("dry-run", "Show what would be updated without making changes", "Anzeigen, was aktualisiert würde"), B("apply", "Apply updates (default is dry-run)", "Aktualisierungen anwenden (Standard ist der Probelauf)", effects=["writes"])]),
"auth whoami": cmd(remote(READ)),
"auth status": cmd(remote(READ)),
"autofix": cmd(DELETE, args=[A("scope")], flags=[CONFIRM()]),
"statute list": cmd(sets=ST), "statute tree": cmd(sets=ST),
"checkpoint list": cmd(flags=[I("limit", "Maximum number of checkpoints to show", "Höchstzahl der Checkpoints", default=100)], sets=ST),
"interaction list": cmd(flags=[B("sorted", "Sort interactions by date instead of streaming", "Nach Datum sortieren")], sets=ST),
"interaction tree": cmd(sets=ST),
"draft create": cmd(WRITE, args=[A("title")], flags=[TS("files", "Files to include in the draft", "Dateien des Entwurfs")]),
"draft delete": cmd(DELETE, args=[A("slug")]),
"draft list": cmd(),
"definition list": cmd(args=[A("file")], flags=[T("file", "File path", "Dateipfad")], sets=ST, aliases=["tree"]),
"replica undo": cmd(READ, derived(bind=["dry-run"]), flags=[T("origin", "Origin whose writes are meant", "Ursprung der gemeinten Schreibvorgänge", required=True), T("since", "Start time", "Anfangszeit", required=True), T("until", "End time", "Endzeit"), worktree(), store(), B("dry-run", "Plan only; change nothing", "Nur planen, nichts ändern", removes=["writes", "deletes"]), js(), lang()], raw=True),
"replica restore": cmd(READ, derived(bind=["dry-run"]), flags=[T("path", "Path to restore", "Wiederherzustellender Pfad"), T("batch", "Batch to restore", "Wiederherzustellender Stapel"), dry(), js()], raw=True),
"replica quarantine": cmd(READ, derived(bind=["dry-run"]), flags=[T("origin", "Origins, comma separated", "Ursprünge, durch Kommas getrennt", required=True), T("since", "Start time", "Anfangszeit", required=True), worktree(), store(), dry(), B("release", "Lift the quarantine", "Quarantäne aufheben"), js(), lang()], raw=True),
"replica intend": cmd(person(DELETE), APPROVAL(), args=ANY, raw=True),
"replica confirm": cmd(person(remote(DELETE)), APPROVAL(), args=ANY, raw=True),
"replica status": cmd(flags=[B("local", "Read only this machine", "Nur diese Maschine lesen"), B("deep", "Check thoroughly", "Gründlich prüfen"), js(), worktree(), store(), lang()], raw=True),
"replica run": cmd(person(remote(DELETE)), SYNC(), args=ANY, raw=True),
"replica conflicts": cmd(flags=[T("loser", "Only edits this origin lost", "Nur Änderungen, die dieser Ursprung verlor"), js(), B("ack", "Acknowledge the notice", "Hinweis quittieren", effects=["writes"]), T("show", "Write the lost bytes of this hash", "Verlorene Bytes dieses Hashs ausgeben"), T("out", "Target file of --show", "Zieldatei für --show", effects=["writes"]), worktree(), store(), lang()], raw=True),
"replica snapshot": cmd(person(remote(WRITE)), SYNC(), args=ANY, raw=True),
"replica compact": cmd(person(remote(DELETE)), SYNC(), args=ANY, raw=True),
"replica compaction": cmd(remote(READ), derived(bind=["plan"]), flags=[B("plan", "Plan the compaction", "Verdichtung planen"), B("apply", "Perform the compaction", "Verdichtung durchführen", effects=["writes", "deletes"]), B("no-blobs", "Keep stored contents", "Gespeicherte Inhalte behalten"), js(), T("origin", "Origin", "Ursprung"), store(), worktree(), lang()], raw=True),
"replica seed": cmd(person(remote(WRITE)), SYNC(), args=ANY, raw=True),
"replica join": cmd(person(remote(DELETE)), SYNC(), args=ANY, raw=True),
"replica verify": cmd(remote(READ), flags=[js(), worktree(), store(), lang()], raw=True),
"replica relocate": cmd(person(remote(DELETE)), SYNC(), args=ANY, raw=True),
"replica self-check": cmd(WRITE, no("Starts trial daemons of the synchronisation.", "Startet Probe-Daemons der Synchronisation."), args=ANY, raw=True),
}
C["replica conflicts"]["mcp"] = derived(omit=["ack", "show", "out"])

seen = set()
def walk(rows, path=()):
    for row in rows:
        name = path + (row["usage"].split()[0],)
        key = " ".join(name)
        if key in C:
            seen.add(key)
            for field in ("arguments", "flags", "flagSets", "vocabulary", "aliases", "raw", "effects", "mcp"):
                row.pop(field, None)
            row.update(C[key])
        elif not row.get("children") and not (path and C.get(" ".join(path), {}).get("raw")):
            raise SystemExit(f"undeclared command: {key}")
        walk(row.get("children", []), name)
for row in current:
    if row["usage"].split()[0] == "technology":
        row["usage"] = "technology"
        if not any(child["usage"].split()[0] == "generate" for child in row["children"]):
            row["children"].append({"usage": "generate <name> <docs|requirements|todos>", "summary": L("Generate the documents of a technology", "Die Dokumente einer Technologie erzeugen")})
DEVELOPER = L(" Only on an explicit instruction of a developer.", " Nur auf ausdrückliche Anweisung aus der Entwicklung.")
for row in current:
    if row["usage"].split()[0] == "goal":
        for child in row["children"]:
            if child["usage"].split()[0] == "change":
                for language, note in DEVELOPER.items():
                    if not child["summary"][language].endswith(note):
                        child["summary"][language] += "." + note
if not any(row["usage"].split()[0] == "completion" for row in current):
    current.append({"usage": "completion <bash|zsh|fish|powershell>", "summary": L("Print the completion script of a shell", "Das Vervollständigungsskript einer Shell ausgeben")})
walk(current)
current = [row for row in current if row["usage"] != "dashboard [arguments]..."]
current.append({"usage": "dashboard [arguments]...", "summary": L("Open the human control plane", "Die Steuerzentrale für Menschen öffnen"), "entrypoint": True,
    **cmd(person(remote(DELETE)), no("The control plane of people; agents never use it.", "Die Steuerzentrale der Menschen; Agenten nutzen sie nie."), args=[A("arguments", variadic=True)])})
missing = set(C) - seen
if missing: raise SystemExit(f"declared but not listed: {sorted(missing)}")

def only_no(rows):
    out = []
    for name, en, de in rows:
        out.append(B(f"only-{name}", f"Only show {en}", f"Nur {de} anzeigen"))
        out.append(B(f"no-{name}", f"Exclude {en}", f"{de[0].upper()}{de[1:]} ausschließen"))
    return out
KINDS = [("technology","technologies","Technologien"),("bundle","bundles","Bundles"),("folder","folders","Ordner"),("file","files","Dateien"),("section","sections","Abschnitte"),("definition","definitions","Definitionen"),("goal","goals","Ziele"),("ticket","tickets","Tickets"),("draft","drafts","Entwürfe"),("policy","policies","Richtlinien"),("contributor","contributors","Mitwirkende"),("checkpoint","checkpoints","Checkpoints"),("statute","statutes","Regeln"),("todo","todos","Aufgaben"),("breach","breaches","Verstöße")]
FILES = [("library","library bundles","Bibliotheks-Bundles"),("schema","schema bundles","Schema-Bundles"),("binary","binary bundles","Binär-Bundles"),("client","client bundles","Client-Bundles"),("site","site bundles","Website-Bundles"),("assets","asset bundles","Asset-Bundles"),("organization","organization folders","Organisationsordner"),("required","required folders","Pflichtordner")]
CODE = [("code","code files","Codedateien"),("script","script files","Skriptdateien"),("config","config files","Konfigurationsdateien"),("lab","lab files","Laborddateien"),("docs","docs files","Dokumentationsdateien"),("resource","resource files","Ressourcendateien"),("template","template files","Vorlagendateien"),("license","license files","Lizenzdateien")]
DEFS = [("implementation","implementation definitions","Implementierungsdefinitionen"),("interface","interface definitions","Schnittstellendefinitionen"),("constant","constant definitions","Konstantendefinitionen")]
CODE[3] = ("lab","lab files","Labordateien")
def dates(first):
    out = []
    for unit, en, de in (("year","years","Jahre"),("month","months","Monate"),("day","days","Tage")):
        pair = [IS(f"only-{unit}", f"Only show {en}", f"Nur {de} anzeigen"), IS(f"no-{unit}", f"Exclude {en}", f"{de} ausschließen")]
        out += pair if first == "only" else pair[::-1]
    return out
tree = only_no(KINDS + FILES + CODE + DEFS) + [
    B("only-open","Only show open items","Nur offene Einträge anzeigen"), B("only-closed","Only show closed items","Nur geschlossene Einträge anzeigen"),
    B("open","Only show open items","Nur offene Einträge anzeigen"), B("closed","Only show closed items","Nur geschlossene Einträge anzeigen"),
    *dates("only"),
    TS("only-contributor-name","Only show specific contributors","Nur bestimmte Mitwirkende anzeigen"), TS("no-contributor-name","Exclude specific contributors","Bestimmte Mitwirkende ausschließen"),
    TS("only-policy-name","Only show specific policies","Nur bestimmte Richtlinien anzeigen"), TS("no-policy-name","Exclude specific policies","Bestimmte Richtlinien ausschließen"),
    T("query","Full-text search query","Volltextsuche")]
stream = [B("show-ignored","Show ignored folders and files","Ignorierte Ordner und Dateien anzeigen"), B("show-generated","Show generated folders and files","Erzeugte Ordner und Dateien anzeigen")] + only_no(CODE + FILES + DEFS) + dates("no") + [
    TS("no-contributor","Exclude contributors","Mitwirkende ausschließen"), TS("only-contributor","Only show contributors","Nur diese Mitwirkenden anzeigen"),
    TS("no-policy","Exclude policies","Richtlinien ausschließen"), TS("only-policy","Only show policies","Nur diese Richtlinien anzeigen"),
    TS("no-breach","Exclude statutes","Regeln ausschließen"), TS("only-breach","Only show statutes","Nur diese Regeln anzeigen"),
    T("filter","Filter string","Filtertext"), T("query","Full-text search query","Volltextsuche"), B("regex","Use regex for filter","Filter als regulären Ausdruck lesen"),
    B("match-case","Match case for filter","Groß-/Kleinschreibung beachten"), B("match-whole-word","Match whole word for filter","Nur ganze Wörter finden")]
status = [B("open","Show only open items","Nur offene Einträge anzeigen"), B("closed","Show only closed items","Nur geschlossene Einträge anzeigen"), T("status","Filter by status (open or closed)","Nach Status filtern (open oder closed)", values=["open","closed"])]
flags = {
    "global": [T("language","Output language (en or de)","Ausgabesprache (en oder de)", default="", values=["en","de"]), T("format","Output format: md, text, json","Ausgabeformat: md, text, json", default="md", values=["md","text","json"]),
        B("md","Markdown output (default)","Markdown-Ausgabe (Standard)"), B("text","Plain text output","Reine Textausgabe"), B("json","Machine-readable JSON output","Maschinenlesbare JSON-Ausgabe"),
        {"name":"verbose","type":"bool","short":"v","usage":L("Verbose output","Ausführliche Ausgabe")}, T("repo","Path to repository root","Pfad zum Repository"),
        {"name":"timeout","type":"duration","default":"5m","usage":L("Maximum execution time","Höchste Laufzeit")}],
    "tree": tree, "stream": stream, "status": status,
}
out = pathlib.Path(sys.argv[1]); out.mkdir(parents=True, exist_ok=True)
def emit(rows, depth=0):
    pad = "  " * depth
    lines = []
    for row in rows:
        kids = row.get("children")
        body = json.dumps({k: v for k, v in row.items() if k != "children"}, ensure_ascii=False, separators=(", ", ": "))
        if kids:
            lines.append(f'{pad}  {body[:-1]}, "children": [\n' + emit(kids, depth + 1) + f'\n{pad}  ]}}')
        else:
            lines.append(f"{pad}  {body}")
    return ",\n".join(lines)
(out / "root.json").write_text("[\n" + emit(current) + "\n]\n")
(out / "flags.json").write_text("{\n" + ",\n".join(f'  {json.dumps(name)}: [\n' + ",\n".join("    " + json.dumps(row, ensure_ascii=False) for row in rows) + "\n  ]" for name, rows in flags.items()) + "\n}\n")
print(len(seen), "commands declared")
