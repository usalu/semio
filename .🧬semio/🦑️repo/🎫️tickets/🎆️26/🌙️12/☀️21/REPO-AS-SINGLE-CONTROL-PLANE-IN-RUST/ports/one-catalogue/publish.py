# 📋️ Writes published.md: every command with its effects, whether agents get it and why. Run from the repository root: python3 -I <this file>
import json, pathlib, sys

HERE = pathlib.Path(__file__).resolve().parent
MIRROR = HERE.parent.parent / "🗑️generated/catalogue-mirror/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🔣️catalog.json"
tree = json.loads((HERE / "staged/root.json").read_text())
catalogue = json.loads(MIRROR.read_text())

# Half a sentence for every domain command that can do more than read, or that is published with a restriction.
WHY = {
    "test": "runs the named tests; writes their outputs",
    "ticket change": "edits one ticket and its issue", "ticket open": "creates one ticket and its issue", "ticket close": "closes one ticket and its issue", "ticket reopen": "reopens one ticket and its issue",
    "ticket purge-artifacts": "plan only: `apply` is removed from the tool",
    "todo create": "adds one todo", "todo change": "edits one todo", "todo delete": "removes one todo",
    "goal change": "edits one goal and its milestone (CLAUDE.md lets agents do this only when told)", "goal open": "creates a goal and milestone (only when told)", "goal close": "closes a goal (only when told)", "goal reopen": "reopens a goal (only when told)",
    "blocker report": "appends to the blocker log", "blocker confirm": "appends to the blocker log", "blocker triage": "appends a coordinator decision", "blocker resolve": "appends to the blocker log",
    "contributor add": "adds one contributor file", "contributor remove": "deletes one contributor",
    "folder create": "makes one folder", "folder move": "moves a folder and rewrites references; lists the affected files and refuses under another agent's claim; needs `--confirm`", "folder delete": "deletes a folder of the shared tree; lists the affected files and refuses under another agent's claim; needs `--confirm`",
    "file create": "makes one file", "file move": "moves a file and rewrites references; lists the affected files and refuses under another agent's claim", "file delete": "deletes a file of the shared tree; lists the affected files and refuses under another agent's claim",
    "section create": "adds a section", "section move": "renames a section", "section delete": "deletes a section; lists the affected files and refuses under another agent's claim", "section integrate": "moves a file into a section", "section extract": "moves a section into a file",
    "move": "moves an artifact; the source disappears; lists the affected files and refuses under another agent's claim; `--confirm` for a folder", "integrate": "folds a file into another; the source disappears; lists the affected files and refuses under another agent's claim", "extract": "moves a section into its own file",
    "rename": "rewrites a token across files; lists the affected files and refuses under another agent's claim; `--confirm` for more than one",
    "sync management": "", "export": "appends the export to the named file", "technology generate": "writes the documents of one technology",
    "update": "plan only: `apply` is removed from the tool", "autofix": "rewrites source files; lists the affected files and refuses under another agent's claim; `--confirm` for more than one",
    "auth whoami": "asks the server who the machine is", "auth status": "asks the server for the sign-in state",
    "draft create": "writes one draft", "draft delete": "deletes one draft",
    "replica undo": "`--dry-run` is bound: shows the plan only", "replica restore": "`--dry-run` is bound", "replica quarantine": "`--dry-run` is bound", "replica compaction": "`--plan` is bound; reads the shared store",
    "replica conflicts": "`ack`, `show` and `out` are removed: nothing is acknowledged or written", "replica verify": "reads the shared store",
}

BUILD = {"land": "names the changeset files first; refuses a file changed since staging unless `--rebase` merges it", "exec": "runs a command; refuses an unpublished `repo` command; the run record names the agent",
    "scheduler run": "as `exec`, through the queue", "capacity run": "as `exec`, under a capacity grant", "fleet mesh call": "runs one gate verb on a peer", "dependencies sync": "downloads locked, hash-verified packages", "dependencies lock": "downloads; changes the lock file", "dependencies ensure": "downloads locked, hash-verified packages", "tools setup": "downloads locked, hash-verified toolchains"}

def domain(rows, path=()):
    for row in rows:
        here = path + (row["usage"].split()[0],)
        if "effects" in row:
            yield " ".join(here), row
        yield from domain(row.get("children", []), here)

def effects(values): return " ".join(values).replace("reads", "R").replace("writes", "W").replace("deletes", "D").replace("remote", "REMOTE").replace("person", "PERSON")
def snake(name): return name.replace(" ", "_").replace("-", "_")

out = ["# What repo offers agents", "", "Effects: R reads, W writes, D deletes or overwrites (destructive hint), REMOTE reaches another machine or service, PERSON needs a person.",
    "Not counted as REMOTE: the event posted to the coordinator when `COMPOSE_SERVER_ADDR` is set, and the replication of the shared tree itself.", "",
    "## Domain commands", "", "| Command | Effects | Agents | Why |", "| --- | --- | --- | --- |"]
rows = list(domain(tree))
for name, row in rows:
    decision, value = next(iter(row["mcp"].items()))
    if decision == "excluded":
        agents, why = "no", value["en"]
    else:
        bound = value.get("bind", []) if decision == "derived" else []
        agents = value if decision == "tool" else snake(name)
        why = WHY.get(name) or "reads only"
        if row["effects"] != ["reads"] and name not in WHY: raise SystemExit(f"{name} changes something and states no reason")
    out.append(f"| {name} | {effects(row['effects'])} | {agents} | {why} |")

out += ["", "## Build operations", "", "| Command | Effects | Agents (tool) | Why not, or restriction |", "| --- | --- | --- | --- |"]
count = 0
for operation in catalogue["operations"]:
    for sub in operation.get("subcommands") or [None]:
        row = sub or operation
        base = operation["name"] + (f" {sub['name']}" if sub else "")
        mcp = row.get("mcp") or operation.get("mcp") or {}
        for item in row.get("verbs") or [None]:
            name = f"{base} {item['name']}" if item else base
            values = (item or row)["effects"]
            tools = [tool.get("name") or snake(base) for tool in mcp.get("tools", [])]
            why = (item or {}).get("excluded") or mcp.get("excluded")
            if why: tools = []
            if mcp.get("fleet"): tools = ["fleet_run_*"]
            if not tools and not why: raise SystemExit(f"{name}: neither a tool nor a reason")
            note = why["en"] if why else BUILD.get(name, "")
            bound = {flag for tool in mcp.get("tools", []) for flag in tool.get("bind", {}) if flag in ("--dry-run",)}
            if tools and bound: note = "plan only: `--dry-run` is bound"
            out.append(f"| {name} | {effects(values)} | {', '.join(tools) or 'no'} | {note} |")
            count += 1

out += ["", "## Not in the tree yet", "", "| Command | Effects | Agents | Comes with |", "| --- | --- | --- | --- |",
    "| git status, diff, history, show, blame | R | git_* (without `page`) | developer-tools `wire.py` (turn 12) |",
    "| terminal | R W PERSON | no: interactive program of a person | turn 12 |",
    "| debug | R W PERSON | no: interactive program of a person | turn 12 |",
    "| debugger list | R | debugger_list | turn 12 |",
    "| debugger setup | R W REMOTE PERSON | no: installs host packages | turn 12 |",
    "| fleet broken dependents | R | fleet_broken_dependents | the row and tool appear once the catalogue synopsis names the verb (turn 9) |"]
(HERE / "published.md").write_text("\n".join(out) + "\n")
print(len(rows), "domain commands,", count, "build commands")
