"""🧮️ Independent oracle of the cleanup settlement trace: the relational SQLite trace of the TypeScript test, replayed from the language-agnostic schedules; prints case id -> trace. It shares no code with the TypeScript or Rust implementation."""
import json, sqlite3, sys

corpus = json.load(open(sys.argv[1]))


def relational_trace(schedule):
    db = sqlite3.connect(":memory:")
    db.execute("CREATE TABLE events(position INTEGER PRIMARY KEY,event TEXT NOT NULL)")
    for index, event in enumerate(schedule):
        db.execute("INSERT INTO events VALUES(?,?)", (index, event))
    row = db.execute(
        "SELECT COALESCE(MIN(CASE WHEN event='close-first' THEN position END),999),"
        "COALESCE(MIN(CASE WHEN event='accept-persistent-handoff' THEN position END),999),"
        "MAX(event IN ('refuse-expired-original','present-copied-grant')),MAX(event='create-owned-backing'),"
        "MAX(event='observe-exact-inactive'),MAX(event='accept-unresolved-handoff'),MAX(event='fail-guard-release'),"
        "MAX(event='publish-body-progress')>MAX(event='join-body-progress'),"
        "MAX(event IN ('replace-backing','fail-observation')),MAX(event='observe-exact-active') FROM events"
    ).fetchone()
    closing, persistent, refused, owned, inactive, transferred, guard_failed, progress_pending, unknown, active = row
    attempts = int(not refused and closing < 999 and persistent > closing and not progress_pending and not unknown and active)
    if refused:
        settlement = "refused"
    elif guard_failed:
        settlement = "unresolved"
    elif persistent < closing:
        settlement = "persistent"
    elif inactive:
        settlement = "physical"
    else:
        settlement = "unresolved"
    if refused:
        guard = "never-acquired"
    elif guard_failed:
        guard = "held"
    elif settlement == "persistent":
        guard = "persistent-reader-release"
    elif settlement == "physical":
        guard = "after-physical-settlement"
    elif transferred:
        guard = "after-unresolved-handoff"
    else:
        guard = "held"
    failures = [r[0] for r in db.execute(
        "SELECT failure FROM (SELECT CASE WHEN event IN ('cancel-body','expire-body-cutoff','activation-child-fails') THEN 'body' "
        "WHEN event='reject-body-progress' OR (event='expire-cleanup-absolute-bound' AND ?=1) THEN 'progress' "
        "WHEN event IN ('expire-cleanup-absolute-bound','fail-deactivation','observe-still-active','replace-backing','fail-observation') THEN 'cleanup' "
        "WHEN event='fail-persistent-publication' THEN 'handoff' WHEN event='fail-guard-release' THEN 'guard' "
        "WHEN event IN ('refuse-expired-original','present-copied-grant') THEN 'admission' END AS failure,MIN(position) AS position FROM events GROUP BY failure) "
        "WHERE failure IS NOT NULL ORDER BY position", (progress_pending,))]
    if progress_pending and "expire-cleanup-absolute-bound" in schedule and "cleanup" not in failures:
        failures.append("cleanup")
    return {"deactivationAttempts": attempts, "guardRelease": guard, "settlement": settlement, "failures": failures}


print(json.dumps({case["id"]: relational_trace(case["schedule"]) for case in corpus["cases"]}, sort_keys=True))
