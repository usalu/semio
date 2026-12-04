"""🔎 Check independently collected dashboard and fleet observations against the acceptance cases."""

import copy
import json
import sqlite3
import sys
from pathlib import Path

CASES = {row["id"]: row for row in json.loads(Path(__file__).with_name("dashboard-fleet-acceptance.json").read_text())["cases"]}


def verify(case, evidence):
    db = sqlite3.connect(":memory:")
    db.execute("create table observations (stage text, session text, worker text, file text, outcome text, verified integer, exit_code integer)")
    rows = evidence["observations"]
    db.executemany("insert into observations values (:stage,:session,:worker,:file,:outcome,:verified,:exitCode)", rows)
    def one(stage):
        found = db.execute("select session, worker, file, outcome, verified, exit_code from observations where stage=?", (stage,)).fetchall()
        if len(found) != 1:
            raise ValueError("exactly one observation required: " + stage)
        return found[0]
    request, launch, terminal = (one(stage) for stage in ("request", "dashboard-launch", "dashboard-terminal"))
    if not request[0] or request[:3] != launch[:3] or launch[:3] != terminal[:3]:
        raise ValueError("dashboard session, worker, and file must stay bound")
    if request[1:3] != (case["worker"], case["file"]) or terminal[3] != case["outcome"]:
        raise ValueError("requested worker, literal file, or outcome changed")
    accepted = db.execute("select session, worker, file, outcome, verified, exit_code from observations where stage='fleet-accept'").fetchall()
    worker = db.execute("select session, worker, file, outcome, verified, exit_code from observations where stage='worker-terminal'").fetchall()
    if case["accepted"]:
        if len(accepted) != 1 or len(worker) != 1 or accepted[0][:3] != request[:3] or worker[0][:3] != request[:3]:
            raise ValueError("accepted worker and terminal receipt must match the request")
        if accepted[0][4] != 1 or worker[0][4] != 1 or worker[0][3] != case["outcome"]:
            raise ValueError("independently verified worker authority and matching outcome required")
        if case["exitCode"] is not None and worker[0][5] != case["exitCode"]:
            raise ValueError("worker exit differs")
    elif accepted or worker:
        raise ValueError("refused operation must not accept a worker")
    if evidence["localExecutions"] != 0:
        raise ValueError("named fleet test must not execute locally")


def self_test():
    for case in CASES.values():
        def row(stage, outcome=None, verified=0, exit_code=None):
            return dict(stage=stage, session="session-1", worker=case["worker"], file=case["file"], outcome=outcome, verified=verified, exitCode=exit_code)
        observations = [row("request"), row("dashboard-launch"), row("dashboard-terminal", case["outcome"])]
        if case["accepted"]:
            observations += [row("fleet-accept", verified=1), row("worker-terminal", case["outcome"], 1, case["exitCode"])]
        evidence = dict(observations=observations, localExecutions=0)
        verify(case, evidence)
        changes = []
        wrong = copy.deepcopy(evidence); wrong["observations"][1]["worker"] = "worker-b"; changes.append(wrong)
        wrong = copy.deepcopy(evidence); wrong["observations"][2]["session"] = "other"; changes.append(wrong)
        wrong = copy.deepcopy(evidence); wrong["localExecutions"] = 1; changes.append(wrong)
        wrong = copy.deepcopy(evidence); wrong["observations"].append(copy.deepcopy(wrong["observations"][1])); changes.append(wrong)
        if case["accepted"]:
            wrong = copy.deepcopy(evidence); wrong["observations"][-1]["verified"] = 0; changes.append(wrong)
        for wrong in changes:
            try:
                verify(case, wrong)
            except ValueError:
                continue
            raise AssertionError("mutation accepted: " + case["id"])
    print("PASS synthetic acceptance vectors and identity/authority mutations")


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        self_test()
    else:
        result = json.load(sys.stdin)
        verify(CASES[result["case"]], result)
        print("PASS " + result["case"])
