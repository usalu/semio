"""🔁️ Independent Python model of the hold rounds of a machine: one shared table of rows, a failure counts only when its request was sent after the running hold ended (after the probe was let through, when one is out), a question about an ended outage lets one probe through, looking changes nothing and one answer clears. `python3 🐍️.py` rewrites the vectors, `--check` fails when they are stale.
Das unabhängige Modell der Sperrrunden einer Maschine."""
import copy,importlib.util,json,pathlib,sys

HELPER = "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py"
SPEC = importlib.util.spec_from_file_location("fixture_update", next(folder / HELPER for folder in pathlib.Path(__file__).resolve().parents if (folder / HELPER).is_file()))
fixtures = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fixtures)

HERE=pathlib.Path(__file__).resolve().parent
POLICY={"holdBaseMilliseconds":5000,"holdMaximumMilliseconds":600000,"holdFactor":2}
OUTAGE,READ="unreachable:http://10.0.0.5:6090","read:http://10.0.0.5:6090"


def hold(attempts):
    return min(POLICY["holdMaximumMilliseconds"],POLICY["holdBaseMilliseconds"]*POLICY["holdFactor"]**(attempts-1))


def ask(at,who="a",key=OUTAGE):
    return {"at":at,"who":who,"op":"ask","key":key}


def look(at,who="a",key=OUTAGE):
    return {"at":at,"who":who,"op":"look","key":key}


def fail(at,sent,who="a",key=OUTAGE):
    return {"at":at,"who":who,"op":"fail","key":key,"sent":sent}


def ok(at,who="a",key=OUTAGE):
    return {"at":at,"who":who,"op":"ok","key":key}


def ladder():
    steps,at=[ask(0),fail(10,0)],10
    for attempts in range(1,10):
        at+=hold(attempts)
        steps+=[ask(at),fail(at+10,at)]
        at+=10
    return steps


SCENARIOS=[
    ("eight-parallel-failures-open-the-first-step",0,None,[ask(0) for _ in range(8)]+[fail(20+n,0) for n in range(8)]),
    ("a-failed-probe-doubles",0,None,[ask(0),fail(10,0),ask(3000),ask(5010),ask(5011),fail(5100,5010),ask(15100),fail(15200,15100)]),
    ("a-success-clears",0,None,[ask(0),fail(10,0),ask(5010),ok(5020),look(5030),fail(6000,5900)]),
    ("a-late-failure-while-the-probe-is-out",0,None,[ask(0),fail(10,0),ask(5010),fail(5020,0),fail(5030,5010),fail(5040,5010)]),
    ("a-late-failure-after-the-hold-ended",0,None,[ask(0),fail(10,0),fail(6000,0),ask(6100),fail(6200,6100)]),
    ("a-late-failure-after-a-success",0,None,[ask(0),fail(10,0),ok(20),fail(30,0)]),
    ("two-processes-share-one-file",1000,None,[ask(0,"b"),ask(0),fail(10,0),fail(500,0,"b"),look(4900,"b"),ask(5010),ask(5100,"b"),fail(5200,5010),fail(5300,0,"b"),ok(20000,"b"),ok(20001)]),
    ("looking-uses-no-probe",0,None,[ask(0),fail(10,0),look(100),look(5010),look(9000),ask(9000),look(9001,"b")]),
    ("a-probe-that-never-reports-is-followed-by-another",0,None,[ask(0),fail(10,0),ask(5010),ask(10010)]),
    ("the-ladder-ends-at-the-maximum",0,None,ladder()),
    ("a-refused-credential-counts-rounds-too",0,None,[ask(0,"a",READ)]+[fail(20+n,0,"a",READ) for n in range(8)]+[look(100,"a",READ),ask(5020,"a",READ)]+[fail(5100+n,5020,"a",READ) for n in range(8)]+[fail(6000,0,"a",READ)]),
    ("a-row-of-the-former-format",0,{OUTAGE:{"attempts":8,"sinceMs":0,"untilMs":600000,"cause":"unreachable","stamp":"former"}},[look(10),ask(10),fail(20,0),ask(600000),fail(600100,600000)]),
]


def run(rows,step):
    at,key,row=step["at"],step["key"],rows.get(step["key"])
    held=row is not None and at<row["untilMs"]
    if step["op"]=="look":
        return "held" if held else "free"
    if step["op"]=="ask":
        if held:
            return "held"
        if row is not None and key==OUTAGE:
            row.update(probeMs=at,untilMs=at+hold(row["attempts"]))
        return "send"
    if step["op"]=="ok":
        rows.pop(key,None)
    elif row is None or step["sent"]>=row.get("probeMs",row["untilMs"]):
        attempts=1 if row is None else row["attempts"]+1
        rows[key]={"attempts":attempts,"sinceMs":at if row is None else row["sinceMs"],"untilMs":at+hold(attempts)}
    return None


def build():
    scenarios=[]
    for name,observe,former,steps in SCENARIOS:
        rows=copy.deepcopy(former or {})
        done=[]
        for step in steps:
            answer=run(rows,step)
            row=rows.get(step["key"])
            done.append({**step,**({} if answer is None else {"answer":answer}),"row":None if row is None else {name:row[name] for name in ("attempts","sinceMs","untilMs","probeMs") if name in row}})
        scenarios.append({"id":name,"observeMilliseconds":observe,**({} if former is None else {"file":former}),"steps":done})
    return {"policy":POLICY,"requests":8,"first":{"attempts":1,"milliseconds":hold(1)},"scenarios":scenarios}


if __name__=="__main__":
    try:
        fixtures.expect_fixture(str(HERE/"🔣️.json"),json.dumps(build(),indent=1)+"\n")
    except fixtures.FixtureMismatch as mismatch:
        sys.exit(str(mismatch))
