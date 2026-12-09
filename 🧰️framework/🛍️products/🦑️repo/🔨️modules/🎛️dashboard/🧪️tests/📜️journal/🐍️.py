#!/usr/bin/env python3
"""📜️ Oracle of the dashboard session journal, in Python.

The journal is one JSON message per line. The Python standard library reads it independently of the Rust crate:
``json`` parses every line and drops what does not parse (a torn last line), and an in-memory ``sqlite3`` database
answers the three questions the case asks as SQL — the last state of every session that was not removed, the
sessions a bounded journal keeps (the longest ended leave first) and the sessions a restart marks interrupted.

@see https://docs.python.org/3/library/sqlite3.html
@see https://docs.python.org/3/library/json.html
@see ./🥒️.feature
@see ../🧫️fixtures/📜️journal/🔣️.json
"""

# region 🔖️Imports
import json
import sqlite3

from semio_repo_test import Adapter, Outcome

# endregion 🔖️Imports


# region 🔖️Reference
VECTORS = "shared://📜️journal/🔣️.json"
RETAINED = 128
COMPACT_FACTOR = 4
COMPACT_FLOOR = 64
LIVE = ("pending", "running", "stopping")


def committed(ctx, name):
    """🧫️ One committed vector group."""
    return json.loads(ctx.input_bytes(VECTORS))[name]


def message(session_id, status, started, pid=None, code=None, ended=None):
    """✉️ The journal message of one session change, as the wire states it."""
    session = {"session_id": session_id, "command": {"cmd": "x", "args": [], "cwd": "", "env": [], "cols": 80, "rows": 24}, "status": status, "pid": pid, "code": code, "started_ms": started}
    if ended is not None:
        session["ended_ms"] = ended
    return {"type": "session_changed", "session": session}


def expand(event):
    """🧬️ The journal messages one vector event stands for."""
    kind = event["kind"]
    if kind == "series":
        return [message(event["id"], event["statuses"][index % len(event["statuses"])], index + 1) for index in range(event["count"])]
    if kind == "ended-series":
        count = event["count"]
        return [message("%s%03d" % (event["idPrefix"], index), "exited", event["startedMsFrom"] + count - 1 - index, ended=event["endedMsFrom"] + index) for index in range(count)]
    if kind == "changed":
        return [message(event["id"], event["status"], event.get("startedMs", 0), event.get("pid"), event.get("code"), event.get("endedMs"))]
    if kind == "removed":
        return [{"type": "session_removed", "session_id": event["id"]}]
    raise AssertionError("unknown journal event kind %r" % kind)


def journal_text(events, torn=""):
    """📄️ The journal file the events write, a torn last line without its newline included."""
    return "".join(json.dumps(item, separators=(",", ":")) + "\n" for event in events for item in expand(event)) + torn


def database():
    """🗄️ An in-memory table of the sessions, filled from journal lines the way the daemon reads them."""
    connection = sqlite3.connect(":memory:")
    connection.execute("CREATE TABLE sessions (id TEXT PRIMARY KEY, status TEXT, started INTEGER, ended INTEGER, pid INTEGER, code INTEGER)")
    return connection


def read(text):
    """📖️ Folds journal text into the table; a line that does not parse is ignored. Returns the table and the number of lines."""
    connection = database()
    lines = 0
    for line in text.split("\n"):
        if line == "":
            continue
        lines += 1
        try:
            item = json.loads(line)
        except ValueError:
            continue
        if item.get("type") == "session_changed":
            session = item["session"]
            connection.execute("INSERT OR REPLACE INTO sessions VALUES (?, ?, ?, ?, ?, ?)", (session["session_id"], session["status"], session["started_ms"], session.get("ended_ms"), session.get("pid"), session.get("code")))
        elif item.get("type") == "session_removed":
            connection.execute("DELETE FROM sessions WHERE id = ?", (item["session_id"],))
    return connection, lines


def retain(connection):
    """✂️ Drops, while more than the limit remain, the ended session that ended longest ago."""
    while connection.execute("SELECT COUNT(*) FROM sessions").fetchone()[0] > RETAINED:
        connection.execute("DELETE FROM sessions WHERE id = (SELECT id FROM sessions WHERE status NOT IN ('pending','running','stopping') ORDER BY COALESCE(ended, started), id LIMIT 1)")


def sessions(connection):
    """🪞️ The projected sessions in the order they started."""
    return [{"id": row[0], "status": row[1], "startedMs": row[2], "endedMs": row[3], "pid": row[4], "code": row[5]} for row in connection.execute("SELECT id, status, started, ended, pid, code FROM sessions ORDER BY started, id")]


def interrupt(connection, ended):
    """⛔️ Marks every live session interrupted, without process and exit code."""
    connection.execute("UPDATE sessions SET status = 'interrupted', pid = NULL, code = NULL, ended = COALESCE(?, ended) WHERE status IN ('pending','running','stopping')", (ended,))


# endregion 🔖️Reference


# region 🔖️Handlers
def projection(ctx):
    """🧮️ The last state of the remaining session, and the journal compacted to its projection."""
    vector = committed(ctx, "projection")
    text = journal_text(vector["events"], vector["torn"])
    connection, lines = read(text)
    retain(connection)
    restored = sessions(connection)
    compacted = lines > len(restored) * COMPACT_FACTOR + COMPACT_FLOOR
    return Outcome({"linesBefore": lines, "restored": restored, "linesAfter": len(restored) if compacted else lines})


def retention(ctx):
    """🗄️ The newest ended sessions of a journal that holds more than it retains."""
    vector = committed(ctx, "retention")
    connection, _ = read(journal_text(vector["events"]))
    retain(connection)
    restored = sessions(connection)
    ended = connection.execute("SELECT MIN(ended), MAX(ended) FROM sessions").fetchone()
    return Outcome({"limit": RETAINED, "count": len(restored), "oldestEndedMs": ended[0], "newestEndedMs": ended[1], "ids": [row["id"] for row in restored]})


def interruption(ctx):
    """⛔️ Without a daemon, and from a starting daemon, every live session comes back interrupted."""
    vector = committed(ctx, "interruption")
    text = journal_text(vector["events"])
    offline, _ = read(text)
    interrupt(offline, None)
    daemon, _ = read(text)
    interrupt(daemon, vector["daemonStartedMs"])
    return Outcome({"offline": sessions(offline), "daemon": sessions(daemon)})


# endregion 🔖️Handlers


# region 🔖️Registration
def adapter():
    """🔮️ Oracle role only: the Python standard library judges the Rust journal."""
    return Adapter("python").oracle("the-journal-projects-sessions-survives-a-torn-line-and-compacts", projection).oracle("the-journal-retains-a-bounded-number-of-sessions", retention).oracle("sessions-alive-without-a-daemon-come-back-interrupted", interruption)


# endregion 🔖️Registration
