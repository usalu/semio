"""🧾 Check command admission fixtures against relational scope and declaration ownership."""
import json
import sqlite3
import sys
from pathlib import Path


def main():
    fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
    plugin = fixture["pluginId"]
    app = fixture["appId"]
    mode = fixture["activeModeId"]
    with sqlite3.connect(":memory:") as database:
        database.executescript("""
            CREATE TABLE mounted(instance INTEGER PRIMARY KEY, plugin TEXT, app TEXT, mode TEXT);
            CREATE TABLE declarations(scope TEXT, plugin TEXT, app TEXT, mode TEXT, command TEXT);
            CREATE TABLE requests(instance INTEGER, scope TEXT, plugin TEXT, app TEXT, mode TEXT, command TEXT);
        """)
        for row in fixture["cases"]:
            scope = row["owner"]
            command = row.get("commandId", fixture["commandId"])
            database.execute("DELETE FROM mounted")
            database.execute("DELETE FROM declarations")
            database.execute("DELETE FROM requests")
            database.execute("INSERT INTO mounted VALUES (7, ?, ?, ?)", (
                plugin, app, "browse" if row.get("inactiveMode") or row.get("switchWhileLoading") else mode,
            ))
            if row["declared"]:
                database.execute("INSERT INTO declarations VALUES (?, ?, ?, ?, ?)", (
                    scope, plugin, app if scope != "plugin" else None, mode if scope == "mode" else None, command,
                ))
            database.execute("INSERT INTO requests VALUES (?, ?, ?, ?, ?, ?)", (
                6 if row.get("retired") else 7,
                scope, "unrelated" if row["foreign"] else plugin,
                ("another-app" if row.get("foreignApp") else app) if scope != "plugin" else None,
                mode if scope == "mode" else None, command,
            ))
            actual, = database.execute("""
                SELECT CASE
                    WHEN m.instance IS NULL THEN 'owner-mismatch'
                    WHEN m.plugin = r.plugin AND (r.app IS NULL OR m.app = r.app)
                        AND (r.mode IS NULL OR m.mode = r.mode)
                        AND EXISTS (
                            SELECT 1 FROM declarations d
                            WHERE (d.scope, d.plugin, d.command) = (r.scope, r.plugin, r.command)
                            AND d.app IS r.app AND d.mode IS r.mode
                        ) THEN 'applied'
                    ELSE 'undeclared-action'
                END
                FROM requests r LEFT JOIN mounted m USING (instance)
            """).fetchone()
            assert actual == row["expect"], (row, actual)
    print(f"SQLite verified {len(fixture['cases'])} command admission scenarios")
    if len(sys.argv) > 2:
        verify_window_scope(json.loads(Path(sys.argv[2]).read_text(encoding="utf-8")))
    if len(sys.argv) > 3:
        verify_staged_mount(json.loads(Path(sys.argv[3]).read_text(encoding="utf-8")))
    if len(sys.argv) > 4:
        verify_transfer_ports(json.loads(Path(sys.argv[4]).read_text(encoding="utf-8")))
    if len(sys.argv) > 5:
        verify_undo_owner(json.loads(Path(sys.argv[5]).read_text(encoding="utf-8")))
    if len(sys.argv) > 6:
        verify_app_find(json.loads(Path(sys.argv[6]).read_text(encoding="utf-8")))


def verify_window_scope(fixture):
    with sqlite3.connect(":memory:") as database:
        database.execute("CREATE TABLE window_actions(window_kind TEXT, verb TEXT)")
        database.execute("INSERT INTO window_actions VALUES (?, ?)", (fixture["windowKinds"][0], fixture["actionId"]))
        for row in fixture["cases"]:
            route, = database.execute("""
                SELECT CASE
                    WHEN :explicit_command THEN 'command'
                    WHEN EXISTS(SELECT 1 FROM window_actions WHERE verb = :verb AND window_kind = :window_kind) THEN 'action'
                    WHEN EXISTS(SELECT 1 FROM window_actions WHERE verb = :verb) THEN 'refused'
                    ELSE 'command'
                END
            """, {"explicit_command": row["explicitCommand"], "window_kind": row["windowKind"], "verb": fixture["actionId"]}).fetchone()
            assert route == row["route"], (row, route)
    print(f"SQLite verified {len(fixture['cases'])} colliding action and command scenarios")


def verify_staged_mount(fixture):
    with sqlite3.connect(":memory:") as database:
        database.execute("CREATE TABLE timeline(event_index INTEGER PRIMARY KEY, event TEXT)")
        database.executemany("INSERT INTO timeline VALUES (?, ?)", enumerate(fixture["events"]))
        owned, = database.execute("""
            WITH mounts AS (
                SELECT event_index FROM timeline WHERE event IN ('open', 'remount')
            ), source AS (
                SELECT event_index FROM timeline WHERE event = 'open'
            ), deliver AS (
                SELECT event_index FROM timeline WHERE event = 'deliver'
            )
            SELECT (SELECT max(mounts.event_index) FROM mounts, deliver WHERE mounts.event_index < deliver.event_index) = source.event_index
                AND NOT EXISTS (
                    SELECT 1 FROM timeline, deliver
                    WHERE event = 'retire' AND timeline.event_index BETWEEN source.event_index AND deliver.event_index
                )
            FROM source
        """).fetchone()
        assert bool(owned) == fixture["expectedPublishedControls"]
        assert ("applied" if owned else "not-applied") == fixture["expectedOutcome"]
    print("SQLite verified staged work remains attached to its original mount")


def verify_transfer_ports(fixture):
    with sqlite3.connect(":memory:") as database:
        database.executescript("""
            CREATE TABLE ports(verb TEXT PRIMARY KEY, capability TEXT);
            INSERT INTO ports VALUES ('saveArtifactFile', 'write'), ('exportArtifactDocument', 'write'),
                ('openArtifactFile', 'read'), ('importArtifactDocument', 'read'),
                ('exportMediaFile', 'write'), ('exportSnapshotFile', 'write');
            CREATE TABLE missing_editor(capability TEXT PRIMARY KEY, refusal TEXT);
            INSERT INTO missing_editor VALUES ('write', 'media-export.program-unavailable'), ('read', 'open-file.editor-unavailable');
        """)
        for row in fixture["cases"]:
            refusal, = database.execute("""
                SELECT CASE WHEN :open THEN m.refusal ELSE 'command.window-owner' END
                FROM ports p JOIN missing_editor m USING (capability) WHERE p.verb = :verb
            """, {"open": row.get("live", True), "verb": row["commandId"]}).fetchone()
            assert refusal == row["refusal"], row
    print(f"SQLite verified {len(fixture['cases'])} app file command routes")


def verify_undo_owner(fixture):
    with sqlite3.connect(":memory:") as database:
        database.execute("CREATE TABLE histories(instance INTEGER PRIMARY KEY, can_undo INTEGER, edit_order INTEGER)")
        for row in fixture["cases"]:
            database.execute("DELETE FROM histories")
            for name in ("source", "focused"):
                history = row[name]
                database.execute("INSERT INTO histories VALUES (?, ?, ?)", (
                    fixture[name + "Instance"], history["canUndo"], history["order"],
                ))
            remote = row["remote"]
            route, = database.execute("""
                SELECT CASE
                    WHEN :phase = 'submitting' AND :remote_order >= edit_order THEN 'blocked'
                    WHEN :remote_undo AND (NOT can_undo OR :remote_order >= edit_order) THEN 'remote'
                    WHEN can_undo THEN 'local'
                    ELSE 'none'
                END
                FROM histories WHERE instance = :source
            """, {
                "source": fixture["sourceInstance"], "phase": remote["phase"],
                "remote_order": remote["order"], "remote_undo": remote["canUndo"],
            }).fetchone()
            assert route == row["route"], (row, route)
    print(f"SQLite verified {len(fixture['cases'])} captured undo command routes")


def verify_app_find(fixture):
    with sqlite3.connect(":memory:") as database:
        database.execute("CREATE TABLE offers(kind TEXT PRIMARY KEY, tool TEXT)")
        database.execute("INSERT INTO offers VALUES (?, ?)", (fixture["windowKindId"], fixture["toolId"]))
        for row in fixture["cases"]:
            outcome, = database.execute("""
                SELECT CASE
                    WHEN :command THEN 'command'
                    WHEN NOT :mounted THEN 'owner-mismatch'
                    WHEN EXISTS(SELECT 1 FROM offers WHERE kind = :kind AND tool = :tool) THEN 'applied'
                    ELSE 'undeclared-action'
                END
            """, {**row, "tool": fixture["toolId"]}).fetchone()
            assert outcome == row["expect"], (row, outcome)
        database.execute("CREATE TABLE panels(shell TEXT, anchor TEXT, tab TEXT, field TEXT PRIMARY KEY)")
        database.executemany("INSERT INTO panels VALUES (:shell, :anchor, :tab, :field)", fixture["panelRouting"])
        for row in fixture["panelCases"]:
            field, = database.execute("""
                SELECT field FROM panels WHERE shell = :shell AND anchor = :anchor AND tab = :tab
            """, {**row, "tab": fixture["panel"]["panelTabId"]}).fetchone()
            assert field == row["expect"], (row, field)
    print(f"SQLite verified {len(fixture['cases'])} Find ownership cases")
    print(f"SQLite verified {len(fixture['panelCases'])} Find panel routes with colliding field keys")


if __name__ == "__main__":
    main()
