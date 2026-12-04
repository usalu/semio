import json
import sqlite3
import sys
from pathlib import Path


def verify_unaided_channel_delivery(db, report):
    source = db.execute(
        "select json_extract(data, '$.clock'), json_extract(action.value, '$.req') "
        "from event, json_each(data, '$.actions') action "
        "where kind = 'WATCH-UNSOLICITED' "
        "and json_extract(data, '$.operation') = 'LocalInteractionQuery' "
        "and json_extract(action.value, '$.action') = 'commit-fill'"
    ).fetchall()
    assert len(source) == 1
    queued, request = source[0]
    shell = db.execute(
        "select json_extract(data, '$.clock'), json_extract(data, '$.current') "
        "from event where kind = 'WATCH-SHELL-EFFECT' and json_extract(data, '$.req') = ? "
        "and json_extract(data, '$.inputSeq') is null",
        (request,),
    ).fetchall()
    assert len(shell) == 1 and shell[0][1] == 1
    assert 0 <= shell[0][0] - queued < 1_000
    solved = db.execute(
        "select json_extract(data, '$.clock'), json_extract(data, '$.instances') "
        "from event where kind = 'probe' and json_extract(data, '$.mark') = 'solved unaided'"
    ).fetchall()
    assert len(solved) == 1 and solved[0][1] == 3 and solved[0][0] > shell[0][0]
    assert not report["errors"]
    assert sum(level == "navigation" for level, _ in report["messages"]) == 1
    print(json.dumps({"request": request, "shellDeliveryMs": shell[0][0] - queued, "solveMs": solved[0][0] - queued, "unaidedInstances": solved[0][1]}))


def main():
    report = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
    db = sqlite3.connect(":memory:")
    db.execute("create table event (kind text not null, data text not null)")
    for level, record in report["messages"]:
        if level == "probe":
            db.execute("insert into event values (?, ?)", ("probe", record))
            continue
        kind, _, data = record.partition(" ")
        if kind.startswith("WATCH-") and data.startswith("{"):
            db.execute("insert into event values (?, ?)", (kind, data))

    if len(sys.argv) > 2 and sys.argv[2] == "unaided-channel":
        verify_unaided_channel_delivery(db, report)
        return

    def marker(name):
        return db.execute(
            "select json_extract(data, '$.clock'), json_extract(data, '$.instances') "
            "from event where kind = 'probe' and json_extract(data, '$.mark') = ?",
            (name,),
        ).fetchone()

    resolved = marker("after Escape")
    terminal = marker("terminal")
    stale = marker("stale before input")
    assert terminal is not None and stale is not None and resolved is not None
    assert (terminal[1], stale[1], resolved[1]) == (0, 0, 3)
    assert stale[0] - terminal[0] >= 15_000
    assert not report["errors"]
    emissions = db.execute(
        "select json_extract(data, '$.clock'), json_extract(data, '$.id'), "
        "json_extract(effect.value, '$.req') from event, json_each(data, '$.effects') effect "
        "where kind = 'WATCH-EFFECTS' and json_extract(effect.value, '$.action') = 'commit-fill'"
    ).fetchall()
    assert len(emissions) == 1
    emitted, turn, request = emissions[0]
    assert emitted < terminal[0]
    assert db.execute(
        "select count(*) from event, json_each(data, '$.effects') effect "
        "where kind = 'WATCH-COMPLETION' and case when effect.type = 'object' then json_extract(effect.value, '$.req') end = ?",
        (request,),
    ).fetchone() == (0,)
    assert db.execute(
        "select count(*) from event where kind = 'WATCH-DRAIN' "
        "and json_extract(data, '$.stopped') = 'idle' "
        "and json_extract(data, '$.nextWake') = '' "
        "and json_extract(data, '$.clock') between ? and ?",
        (emitted, stale[0]),
    ).fetchone()[0] > 0
    shell = db.execute(
        "select json_extract(data, '$.clock'), json_extract(data, '$.current') "
        "from event where kind = 'WATCH-SHELL-EFFECT' and json_extract(data, '$.req') = ?",
        (request,),
    ).fetchall()
    if shell:
        assert len(shell) == 1
        dispatched, current = shell[0]
        assert stale[0] < dispatched < resolved[0] and current == 1
        assert db.execute(
            "select count(*) from event, json_each(data, '$.actions') effect "
            "where kind = 'WATCH-TRANSPORT-EFFECT' and json_extract(data, '$.id') = ? "
            "and json_extract(effect.value, '$.req') = ?",
            (turn, request),
        ).fetchone() == (1,)
    print(json.dumps({"turn": turn, "request": request, "staleMs": stale[0] - terminal[0], "instancesAfterEscape": resolved[1], "shellAfterStale": bool(shell)}))


if __name__ == "__main__":
    main()
