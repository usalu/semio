#!/usr/bin/env python3
"""🧟️ Appends the arrival-order sequences of record-answer to the shared learner-lifecycle vectors, every expected decision and view computed by the Python reference of the case. Run from the repository root: `python3 <this file>`; it replaces the sequences it owns (ids starting with `arrival-`) and leaves the rest untouched."""
import hashlib
import importlib.util
import json
import os
import sys

ROOT = "🧰️framework/🛍️products/📚️course/🧪️tests/🧾️learner-lifecycle"
VECTORS = "🧰️framework/🛍️products/📚️course/🧪️tests/🧫️fixtures/🧾️learner-lifecycle/🔣️.json"


def load(alias, folder):
    path = os.path.join(ROOT, folder, "🐍️.py")
    spec = importlib.util.spec_from_file_location(alias, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[alias] = module
    spec.loader.exec_module(module)
    return module


load("semio_quiz_lifecycle_sheet", "🧗️challenge-and-sheet")
load("semio_quiz_lifecycle_scoring", "✅️answers-and-scoring")
LC = load("semio_quiz_lifecycle_learner", "📇️handles-and-learner")

document = json.load(open(VECTORS, encoding="utf-8"))
quizzes = {quiz["id"]: {"quiz": quiz, "revision": document["revisions"][quiz["id"]]} for quiz in document["quizzes"]}
BASE = 1790900000000
TASK = "cooling-strategies"
SHEET = sys.modules["semio_quiz_lifecycle_sheet"]


def classes(items):
    """✍️ Four answers that differ in what they assign, over the items the run's sheet shows."""
    first, second, third = items[0], items[1], items[2]
    return {
        "a": {"kind": "classification", "assignments": {first: "passive"}},
        "b": {"kind": "classification", "assignments": {first: "active"}},
        "c": {"kind": "classification", "assignments": {first: "active", second: "passive"}},
        "d": {"kind": "classification", "assignments": {first: "active", second: "passive", third: "passive"}},
    }


def hexid(label):
    return hashlib.md5(label.encode()).hexdigest()


class Play:
    def __init__(self, label):
        self.label, self.count, self.steps = label, 0, []
        self.learner, self.run = hexid("learner-" + label), hexid("run-" + label)
        self.given = [{"type": "learner-registered", "learner": self.learner, "identity": {"kind": "pseudonym", "handle": "Arrival " + label}, "at": BASE}]
        self.state = LC.empty_learner_state(self.learner)
        self.state = LC.evolve_learner(self.state, self.given[0])
        self.now = BASE + 60000

    def decide(self, command, now):
        self.now = now
        decision = LC.decide_learner(self.state, command, {"now": now, "course": document["course"], "quizzes": quizzes, "limits": document["limits"]})
        for event in decision.get("events", []):
            self.state = LC.evolve_learner(self.state, event)
        self.steps.append({"command": command, "now": now, "expected": decision})

    def command(self, kind, **fields):
        self.count += 1
        return {"type": kind, "id": hexid("command-%s-%d" % (self.label, self.count)), "learner": self.learner, **fields}

    def start(self, at=BASE + 120000):
        self.decide(self.command("start-run", run=self.run, quiz="cooling-basics", challenge="medium", at=at), at)
        found = LC.run_of(self.state, self.run)
        sheet = SHEET.sheet_of(quizzes["cooling-basics"]["quiz"], found["seed"], "medium")
        self.classes = classes([item["id"] for item in next(task for task in sheet["tasks"] if task["id"] == TASK)["items"]])

    def answer(self, key, at, arrives, task=TASK, again=None):
        command = self.command("record-answer", run=self.run, task=task, answer=self.classes[key], at=at)
        if again is not None:
            command["id"] = again
        self.decide(command, arrives)
        return command["id"]

    def submit(self, arrives):
        self.decide(self.command("submit-run", run=self.run), arrives)

    def sequence(self):
        return {"id": "arrival-" + self.label, "learner": self.learner, "given": self.given, "steps": self.steps, "views": {"runs": [self.run], "expected": {"learner": LC.learner_view(self.state), "runs": {self.run: LC.run_view(self.state, self.run, quizzes)}}}}


def late():
    play = Play("a-late-request-never-overwrites-a-newer-answer")
    play.start()
    play.answer("a", BASE + 130000, BASE + 130500)
    play.answer("c", BASE + 150000, BASE + 150500)
    play.answer("a", BASE + 130000, BASE + 190000)
    play.submit(BASE + 200000)
    return play


def duplicate():
    play = Play("b-the-same-answer-twice-records-once")
    play.start()
    play.answer("c", BASE + 140000, BASE + 140500)
    play.answer("c", BASE + 140000, BASE + 141000)
    play.answer("b", BASE + 135000, BASE + 142000)
    play.submit(BASE + 150000)
    return play


def retried():
    play = Play("c-a-retry-under-another-id-after-a-newer-answer")
    play.start()
    first = play.answer("a", BASE + 130000, BASE + 130200)
    play.answer("b", BASE + 140000, BASE + 140200)
    play.answer("a", BASE + 130000, BASE + 160000, again=first)
    play.answer("a", BASE + 130000, BASE + 170000)
    play.answer("d", BASE + 180000, BASE + 180200)
    play.submit(BASE + 190000)
    return play


def devices():
    play = Play("d-two-devices-of-one-learner")
    play.start()
    play.answer("b", BASE + 150000, BASE + 150300)
    play.answer("a", BASE + 140000, BASE + 151000)
    play.answer("c", BASE + 160000, BASE + 152000)
    play.answer("a", BASE + 155000, BASE + 153000)
    play.submit(BASE + 160000)
    return play


def instants():
    play = Play("e-the-same-instant-and-older-claims")
    play.start()
    play.answer("a", BASE + 130000, BASE + 131000)
    play.answer("b", BASE + 130000, BASE + 132000)
    play.answer("b", BASE + 130000, BASE + 133000)
    play.answer("a", BASE + 100000, BASE + 134000)
    play.answer("b", BASE + 90000, BASE + 135000)
    play.submit(BASE + 140000)
    return play


def tasks():
    play = Play("f-each-task-keeps-its-own-order")
    play.start()
    play.answer("a", BASE + 150000, BASE + 150100)
    play.answer("c", BASE + 140000, BASE + 151000, task="cooling-strategies")
    other = {"kind": "sorting", "order": ["bedroom", "office", "server-room"]}
    command = play.command("record-answer", run=play.run, task="cooling-loads", answer=other, at=BASE + 140000)
    play.decide(command, BASE + 152000)
    play.submit(BASE + 160000)
    return play


def rederive(sequence):
    """🎞️ Replays the commands of a sequence through the reference and stores what it decides and the views it ends with."""
    state = LC.empty_learner_state(sequence["learner"])
    for event in sequence["given"]:
        state = LC.evolve_learner(state, event)
    revisions = dict(document["revisions"])
    for step in sequence["steps"]:
        revisions.update(step.get("revisions", {}))
        at = {quiz["id"]: {"quiz": quiz, "revision": revisions[quiz["id"]]} for quiz in document["quizzes"]}
        decision = LC.decide_learner(state, step["command"], {"now": step["now"], "course": document["course"], "quizzes": at, "limits": sequence.get("limits", document["limits"])})
        step["expected"] = decision
        for event in decision.get("events", []):
            state = LC.evolve_learner(state, event)
    runs = sequence["views"]["runs"]
    sequence["views"]["expected"] = {"learner": LC.learner_view(state), "runs": {run: LC.run_view(state, run, at) for run in runs}}


def ascending_clock():
    """🕰️ The claims of `the-clock` on one task arrive oldest first with an answer each, so the order of a task never supersedes the clamp being shown."""
    clock = next(sequence for sequence in document["learners"] if sequence["id"] == "the-clock")
    claimed = [clock["steps"][index] for index in (6, 3, 5, 4)]
    if len({json.dumps(step["command"]["answer"]) for step in claimed}) > 1:
        return
    for position, step in enumerate(claimed):
        step["command"]["answer"]["guesses"]["bathroom"] = 23.5 + position / 10
    clock["steps"][3:7] = claimed
    for position, step in enumerate(clock["steps"][3:7]):
        step["now"] = 1790111220000 + position * 60000
    rederive(clock)


ascending_clock()
for sequence in document["learners"] + document["malformed"]["learners"]:
    if "views" in sequence:
        rederive(sequence)
learners = [builder().sequence() for builder in (late, duplicate, retried, devices, instants, tasks)]
document["learners"] = [sequence for sequence in document["learners"] if not sequence["id"].startswith("arrival-")] + learners
for sequence in learners:
    skipped = [index for index, step in enumerate(sequence["steps"]) if step["expected"] == {"events": []}]
    print(sequence["id"], "superseded steps:", skipped, [list(step["expected"].keys()) for step in sequence["steps"]])
with open(VECTORS, "w", encoding="utf-8") as out:
    out.write(json.dumps(document, indent=2, ensure_ascii=False) + "\n")
