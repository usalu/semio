#!/usr/bin/env python3
"""🧮️ Independent second implementation of the parametric-run rules; writes the four language-agnostic fixtures.

Run with `python3 -I`. `--check` compares the committed fixtures instead of writing them.
"""
import itertools
import json
import pathlib
import sys

A = pathlib.Path(__file__).resolve().parents[7] / "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any"

PARAMETERS = {
    "materialThickness": ("materials", "thickness_m", "Layer thickness", "Schichtdicke", "m", lambda v: 0 < v <= 2),
    "materialConductivity": ("materials", "conductivity_w_m_k", "Conductivity", "Wärmeleitfähigkeit", "W/(m·K)", lambda v: 0 < v <= 500),
    "windowUValue": ("fenestrations", "u_value_w_m2k", "Window U-value", "Fenster-U-Wert", "W/(m²·K)", lambda v: 0 < v <= 10),
    "windowShgc": ("fenestrations", "shgc", "Window solar heat gain coefficient", "Fenster-g-Wert", "", lambda v: 0 <= v <= 1),
    "northAxis": (None, "north_axis_deg", "Building rotation", "Gebäudedrehung", "°", lambda v: -360 <= v <= 360),
    "infiltrationRate": ("infiltrations", "design_flow_ach", "Infiltration rate", "Infiltrationsrate", "1/h", lambda v: 0 <= v <= 50),
    "lightingPower": ("lighting", "watts_per_area", "Lighting power", "Beleuchtungsleistung", "W/m²", lambda v: 0 <= v <= 200),
    "equipmentPower": ("equipment", "watts_per_area", "Equipment power", "Geräteleistung", "W/m²", lambda v: 0 <= v <= 500),
}

MODEL = {
    "materials": [{"id": 10, "name": "Insulation"}],
    "fenestrations": [
        {"id": 50, "name": "South: left", "surface_id": 30, "u_value_w_m2k": 3.0, "shgc": 0.7, "vlt": 0.7, "area_m2": 6.0, "height_m": 2.0, "sill_height_m": 0.2, "frame_conductance_w_k": 0.0, "divider_conductance_w_k": 0.0, "overhang_depth_m": 0.0, "overhang_offset_m": 0.0, "fin_depth_m": 0.0, "fin_offset_m": 0.0, "glazing_construction_id": None},
        {"id": 51, "name": "Stacked", "surface_id": 30, "u_value_w_m2k": 3.0, "shgc": 0.7, "vlt": 0.7, "area_m2": 1.0, "height_m": 1.0, "sill_height_m": 0.2, "frame_conductance_w_k": 0.0, "divider_conductance_w_k": 0.0, "overhang_depth_m": 0.0, "overhang_offset_m": 0.0, "fin_depth_m": 0.0, "fin_offset_m": 0.0, "glazing_construction_id": 20},
    ],
    "infiltrations": [{"id": 60, "zone_id": 1, "schedule_id": 1, "method": "ScheduledAch", "design_flow_ach": 0.5, "flow_per_exterior_area_m3_s_m2": 0.0, "effective_leakage_area_m2": 0.0, "discharge_coefficient": 0.0, "stack_height_m": 0.0, "constant_term_coefficient": 0.0, "temperature_term_coefficient": 0.0, "velocity_term_coefficient": 0.0, "velocity_squared_term_coefficient": 0.0}],
    "lighting": [{"id": 70, "zone_id": 1, "schedule_id": 1, "watts_per_area": 8.0, "radiant_fraction": 0.4, "visible_fraction": 0.2, "return_air_fraction": 0.0}],
    "equipment": [],
}
BASE = {"materials": {10: {"thickness_m": 0.1, "conductivity_w_m_k": 0.04}}}


def axis(parameter, values, target=None):
    return {"parameter": parameter, "target": target, "values": values}


def validate(axes):
    faults = [] if 1 <= len(axes) <= 3 else [[None, "axisCount"]]
    for index, this in enumerate(axes):
        kind, _, _, _, _, admits = PARAMETERS[this["parameter"]]
        target = this["target"]
        if any(e["parameter"] == this["parameter"] and (e["target"] == target or None in (e["target"], target)) for e in axes[:index]):
            faults.append([index, "duplicateAxis"])
        entities = MODEL.get(kind, [])
        chosen = [e for e in entities if target in (None, e["id"])]
        if kind is not None and not entities:
            faults.append([index, "nothingToVary"])
        elif target is None and kind == "materials":
            faults.append([index, "targetRequired"])
        elif target is not None and target not in [e["id"] for e in entities]:
            faults.append([index, "unknownTarget"])
        elif (kind == "fenestrations" and any(e["glazing_construction_id"] is not None for e in chosen)) or (kind == "infiltrations" and any(e["method"] != "ScheduledAch" for e in chosen)):
            faults.append([index, "ineffective"])
        values = this["values"]
        if not 1 <= len(values) <= 8:
            faults.append([index, "valueCount"])
        if not all(admits(v) for v in values):
            faults.append([index, "valueOutOfRange"])
        if len(set(values)) != len(values):
            faults.append([index, "duplicateValue"])
    runs = 1
    for this in axes:
        runs *= len(this["values"])
    if runs + 1 > 16:
        faults.append([None, "runCount"])
    return faults


def expand(axes):
    return [[]] + [[{"parameter": a["parameter"], "target": a["target"], "value": v} for a, v in zip(axes, row)] for row in itertools.product(*(a["values"] for a in axes))]


def german(value):
    return repr(float(value)).removesuffix(".0")


def label(settings, locale):
    if not settings:
        return "Baseline" if locale == "en" else "Ausgangsvariante"
    parts = []
    for setting in settings:
        kind, _, en, de, unit, _ = PARAMETERS[setting["parameter"]]
        name = ""
        if setting["target"] is not None:
            entity = next(e for e in MODEL[kind] if e["id"] == setting["target"])
            name = " " + entity.get("name", f"#{entity['id']}").replace(":", " ").replace(";", " ")
        value = german(setting["value"])
        if locale == "de":
            value = value.replace(".", ",")
        parts.append(f"{en if locale == 'en' else de}{name} {value} {unit}".rstrip())
    return " · ".join(parts)


def applied(settings):
    state = {
        "northAxisDeg": 0.0,
        "thicknessM": 0.1,
        "conductivity": 0.04,
        "windows": [[w["u_value_w_m2k"], w["shgc"]] for w in MODEL["fenestrations"]],
        "infiltrationAch": [i["design_flow_ach"] for i in MODEL["infiltrations"]],
        "lightingWPerM2": [l["watts_per_area"] for l in MODEL["lighting"]],
    }
    for setting in settings:
        parameter, target, value = setting["parameter"], setting["target"], setting["value"]
        if parameter == "northAxis":
            state["northAxisDeg"] = value
        elif parameter == "materialThickness":
            state["thicknessM"] = value
        elif parameter == "materialConductivity":
            state["conductivity"] = value
        elif parameter in ("windowUValue", "windowShgc"):
            for window, row in zip(MODEL["fenestrations"], state["windows"]):
                if target in (None, window["id"]):
                    row[0 if parameter == "windowUValue" else 1] = value
        elif parameter == "infiltrationRate":
            state["infiltrationAch"] = [value if target in (None, o["id"]) else o["design_flow_ach"] for o in MODEL["infiltrations"]]
        elif parameter == "lightingPower":
            state["lightingWPerM2"] = [value if target in (None, o["id"]) else o["watts_per_area"] for o in MODEL["lighting"]]
    return state


def variation_fixture():
    admissible = [axis("materialThickness", [0.05, 0.2], 10), axis("windowShgc", [0.3, 0.5, 0.6], 50), axis("northAxis", [90])]
    cases = {
        "admissible": admissible,
        "allAxesOnOneObject": [axis("infiltrationRate", [0.1, 1]), axis("lightingPower", [4])],
        "noAxis": [],
        "fourAxes": [axis("northAxis", [1]), axis("lightingPower", [1]), axis("infiltrationRate", [1]), axis("materialThickness", [0.1], 10)],
        "duplicateAndOverlap": [axis("lightingPower", [1], 70), axis("lightingPower", [2])],
        "materialWithoutTarget": [axis("materialThickness", [0.1])],
        "unknownTarget": [axis("materialConductivity", [0.1], 99)],
        "noEquipment": [axis("equipmentPower", [1])],
        "glazedWindowAmongAll": [axis("windowUValue", [1.1])],
        "badValues": [axis("windowShgc", [1.5, 0.2, 0.2], 50)],
        "noValues": [axis("northAxis", [])],
        "tooManyRuns": [axis("northAxis", [0, 90, 180, 270]), axis("lightingPower", [1, 2, 3, 4])],
        "nineValues": [axis("northAxis", list(range(9)))],
    }
    matrix = expand(admissible)
    probes = [matrix[1], matrix[-1], expand(cases["allAxesOnOneObject"])[1], expand([axis("materialConductivity", [0.03], 10), axis("windowUValue", [0.9], 50)])[1]]
    return {
        "model": MODEL,
        "cases": [{"name": name, "axes": axes, "faults": validate(axes), "runs": len(expand(axes))} for name, axes in cases.items()],
        "matrix": matrix,
        "labels": [{"settings": s, "en": label(s, "en"), "de": label(s, "de")} for s in [matrix[0], matrix[1], matrix[-1]]],
        "applications": [{"settings": s, "after": applied(s)} for s in probes],
        "parsed": [{"text": text, "values": values} for text, values in [("0.05; 0.1 0,2", [0.05, 0.1, 0.2]), ("  ", []), ("1;x", None), ("inf", None)]],
    }


BASE_REVISION = 1


TERMINAL = ("finalized", "aborted", "faulted")
FIGURES = 13


class Queue:
    """🚦️ The queue as a plain fold, written from the design table."""

    def __init__(self, length):
        self.status = ["waiting"] * length
        self.status[0] = "requested"
        self.computed = [0] * length
        self.id, self.round, self.base = 1, 0, BASE_REVISION
        self.run, self.index, self.end, self.share, self.attempts, self.progress = None, 0, None, 0.0, 0, (0, None)
        self.log = []

    def emit(self, *record):
        if record[0] in ("a", "d"):
            self.log = [r for r in self.log if not (r[0] == record[0] and r[1] == record[1])]
        self.log.append(record)

    def active(self):
        return bool(self.status) and not self.end

    def ticket(self):
        return [self.id, self.round, self.index] if self.active() and self.status[self.index] in ("requested", "running") else None

    def requested(self):
        return self.index if self.active() and self.status[self.index] == "requested" else None

    def see(self, run, state, tag=None, completed=0, total=None, outcome=None):
        if self.ticket() is None or tag != self.ticket():
            return
        previous = self.progress if self.status[self.index] == "running" and self.run == run else (0, None)
        if not (self.status[self.index] == "running" and self.run == run):
            self.emit("b", self.index, run)
        self.run, self.progress, self.status[self.index] = run, (completed, total), "running"
        if previous != self.progress:
            self.emit("a", self.index, completed, "-" if total is None else total)
        self.share = min(completed / total, 1.0) if total else 0.0
        if state in ("aborting", "aborted"):
            return self.stop("cancelled")
        if state not in ("complete", "finalizing", "finalized", "faulted"):
            return
        done = state != "faulted" and outcome is not None
        if done:
            self.computed[self.index] = self.base
            self.emit("c", self.index, ",".join(number_text(v) for v in outcome) if isinstance(outcome, list) else number_text(outcome))
        else:
            self.emit("f", self.index, "faulted" if state == "faulted" else "unreadable")
        self.status[self.index] = "done" if done else ("faulted" if state == "faulted" else "unreadable")
        self.settle(self.index == 0 and not done)

    def settle(self, baseline_failed):
        self.run, self.share = None, 0.0
        later = [i for i in range(self.index + 1, len(self.status)) if self.status[i] == "waiting"]
        if baseline_failed:
            self.finish("baselineFailed")
        elif later:
            self.request(later[0])
        else:
            self.finish("finished")

    def request(self, index):
        self.index, self.attempts = index, 0
        self.status[index] = "requested"
        self.emit("r", index)

    def finish(self, end):
        self.end, self.run, self.share = end, None, 0.0
        self.emit("e", end)

    def stop(self, end):
        if self.active():
            self.finish(end)
            self.status = ["waiting" if s in ("requested", "running") else s for s in self.status]

    def cancel(self, _=0):
        self.stop("cancelled")

    def skip(self, index):
        if not self.active() or index >= len(self.status) or self.status[index] not in ("waiting", "requested", "running"):
            return False
        if index == 0:
            self.stop("cancelled")
            return True
        current = self.status[index] != "waiting"
        self.status[index] = "cancelled"
        self.emit("k", index)
        if current:
            self.settle(False)
        return True

    def supersede(self, revision):
        if self.requested() is not None and revision != self.base:
            self.stop("superseded")

    def proceed(self, revision):
        if self.end != "superseded":
            return False
        self.base, self.round, self.end = revision, self.round + 1, None
        self.emit("n", revision_text(revision))
        self.request(0)
        return True

    def discard(self, _=0):
        if self.active():
            return False
        self.status, self.computed, self.end, self.index, self.attempts, self.round, self.base = [], [], None, 0, 0, 0, 0
        self.log = [("x", self.id)]
        return True

    def beat(self, limit):
        if self.requested() is None:
            return
        if self.attempts < limit:
            self.attempts += 1
            self.emit("d", self.index, self.attempts)
        else:
            self.status[self.index] = "unstarted"
            self.emit("f", self.index, "unstarted")
            self.settle(self.index == 0)

    def resume(self, seen_run):
        if self.ticket() is None or (self.status[self.index] == "running" and self.run == seen_run):
            return
        self.run, self.share, self.attempts = None, 0.0, 0
        self.status[self.index] = "requested"
        self.emit("u", self.index)

    def view(self):
        settled = sum(s in ("done", "faulted", "unreadable", "unstarted", "cancelled") for s in self.status)
        stale = [i for i, s in enumerate(self.status) if s == "done" and self.computed[i] != self.base]
        return {"status": list(self.status), "stale": stale, "end": self.end, "requested": self.requested(), "running": self.run if self.active() and self.status[self.index] == "running" else None, "share": (settled + self.share) / len(self.status) if self.status else 0.0}


def revision_text(revision):
    return f"{revision:02x}" * 32


def number_text(value):
    return "NaN" if value is None else repr(float(value)).removesuffix(".0")


def journal_text(records):
    return "|".join("~".join(str(field) for field in record) for record in records)


def sight(run, state, entry=None, round=0, queue=1, **more):
    return {"run": run, "state": state, "tag": None if entry is None else [queue, round, entry], "completed": more.get("completed", 0), "total": more.get("total"), "outcome": more.get("outcome")}


def queue_fixture():
    scripts = {
        "completesAllWithOneFault": [sight(5, "running", 0, completed=3, total=12), sight(5, "paused", 0, completed=6, total=12), sight(5, "complete", 0, completed=12, total=12, outcome=1), sight(5, "finalized", 0, outcome=1), sight(6, "faulted", 1), sight(7, "finalized", 2, outcome=3)],
        "aRunStartedByHandNeverCounts": [sight(5, "complete", outcome=9), sight(6, "running", 0, queue=2), sight(7, "complete", 1, outcome=9), sight(8, "complete", 0, outcome=1)],
        "baselineFails": [sight(5, "faulted", 0)],
        "unreadableVariant": [sight(5, "complete", 0, outcome=1), sight(6, "complete", 1)],
        "userAborts": [sight(5, "complete", 0, outcome=1), sight(6, "aborted", 1)],
        "cancelled": [sight(5, "complete", 0, outcome=1), sight(6, "running", 1, completed=1, total=4), "cancel", sight(6, "complete", 1, outcome=2)],
        "cancelsAWaitingRun": [sight(5, "running", 0), "skip:2", sight(5, "complete", 0, outcome=1), sight(6, "complete", 1, outcome=2)],
        "cancelsTheCurrentRun": [sight(5, "complete", 0, outcome=1), sight(6, "running", 1), "skip:1", sight(6, "complete", 1, outcome=2), sight(7, "complete", 2, outcome=3)],
        "cancelsTheBaseline": [sight(5, "running", 0), "skip:0"],
        "editStopsAfterTheCurrentRun": [sight(5, "running", 0), "supersede:2", sight(5, "complete", 0, outcome=1), "supersede:2"],
        "continuesWithTheChangedModel": [sight(5, "complete", 0, outcome=1), sight(6, "complete", 1, outcome=2), "supersede:2", "continue:2", sight(5, "finalized", 0, outcome=1), sight(8, "complete", 0, 1, outcome=4), sight(9, "complete", 2, 1, outcome=5)],
        "discardsAStoppedQueue": [sight(5, "complete", 0, outcome=1), "discard", "supersede:2", "discard", "continue:2"],
        "baselineNeverStarts": ["beat:2", "beat:2", "beat:2"],
        "variantNeverStarts": [sight(5, "complete", 0, outcome=1), "beat:1", "beat:1"],
        "resumesAfterReload": [sight(5, "complete", 0, outcome=1), sight(6, "running", 1), "resume:6", "resume:0", sight(1, "complete", 1, outcome=2)],
    }
    result = []
    for name, steps in scripts.items():
        queue = Queue(3)
        expected = []
        for step in steps:
            if isinstance(step, str):
                verb, _, value = step.partition(":")
                getattr(queue, "proceed" if verb == "continue" else verb)(int(value or 0))
            else:
                queue.see(**step)
            expected.append(queue.view())
        result.append({"name": name, "steps": steps, "expected": expected})
    return {"runs": 3, "baseRevision": BASE_REVISION, "scripts": result}


def figures(seed):
    return [float(seed * 10 + index) for index in range(FIGURES)]


def driver_fixture():
    """🚂️ Verbs of the driver with the journal they leave behind and what they ask the host for."""
    plan = [[], [{"parameter": "northAxis", "target": None, "value": 90.0}], [{"parameter": "materialThickness", "target": 10, "value": 0.2}]]
    plan_text = ";".join(",".join(f"{s['parameter']}:{'' if s['target'] is None else s['target']}:{number_text(s['value'])}" for s in run) for run in plan)
    queued = [("q", revision_text(BASE_REVISION), 1, plan_text), ("r", 0)]

    def advance(seen=None, revision=BASE_REVISION, held=True, resume=False):
        return {"op": "advance", "seen": seen, "revision": revision, "held": held, "resume": resume}

    def cancel(entry, seen=None):
        return {"op": "cancel", "entry": entry, "seen": seen}

    def verb(op, revision=BASE_REVISION):
        return {"op": op, "seen": None, "revision": revision}

    def done(run, entry, round=0, state="finalized"):
        return sight(run, state, entry, round, outcome=figures(run))

    scripts = {
        "variantsAreReadThenDismissed": [advance(), advance(), advance(sight(1, "running")), advance(sight(1, "running", 0, completed=1, total=4)), advance(done(1, 0, state="complete")), advance(done(1, 0)), advance(sight(2, "running", 1)), advance(done(2, 1)), advance(done(3, 2)), advance()],
        "aRunWithoutThisQueuesTagNeverCounts": [advance(), advance(sight(7, "finalized", outcome=figures(7))), advance(sight(8, "finalized", 0, queue=9, outcome=figures(8)))],
        "editStopsAfterTheCurrentRunAndTheUserContinues": [advance(), advance(sight(1, "running", 0), revision=2), advance(done(1, 0), revision=2), advance(revision=2), verb("continue", 2), advance(revision=2), advance(done(1, 0), revision=2), advance(done(2, 0, 1), revision=2)],
        "discardAndContinueAreRefusedWhileRunning": [verb("continue", 2), verb("discard"), advance(sight(1, "running", 0)), cancel(None, sight(1, "running", 0)), advance(sight(1, "aborted", 0)), verb("discard"), verb("continue", 2), advance()],
        "losingTheHoldCancels": [advance(), advance(sight(1, "running", 0), held=False), advance(sight(1, "aborted", 0), held=False)],
        "aStartingRunCanBeCancelled": [advance(), advance(done(1, 0)), cancel(1), cancel(0), advance(sight(2, "running", 1)), advance(sight(2, "aborted", 1))],
    }
    result = []
    for name, steps in scripts.items():
        queue = Queue(3)
        queue.log = list(queued)
        expected = []
        for step in steps:
            seen, op = step["seen"], step["op"]
            turn = {"start": False, "abort": None, "dismiss": None, "again": False}

            def own():
                return bool(seen and seen["tag"] and seen["tag"][0] == queue.id)

            def sweep():
                if own() and seen["tag"] != queue.ticket():
                    if seen["state"] in TERMINAL:
                        turn["dismiss"] = seen["run"]
                    elif seen["state"] in ("starting", "running", "paused"):
                        turn["abort"] = seen["run"]

            if op in ("advance", "cancel") and seen:
                queue.see(**seen)
            if op == "advance":
                if not step["held"]:
                    queue.stop("cancelled")
                if step["resume"]:
                    queue.resume(seen["run"] if seen and seen["tag"] == queue.ticket() else None)
                queue.supersede(step["revision"])
                if not (seen and seen["state"] not in TERMINAL and (seen["tag"] is None or own())):
                    queue.beat(60)
                    turn["start"] = queue.requested() is not None and queue.attempts % 10 == 1
                sweep()
                turn["again"] = queue.active() or own()
                answer = turn
            elif op == "cancel":
                entry = step["entry"]
                if entry is None:
                    queue.stop("cancelled")
                    accepted = True
                else:
                    accepted = queue.skip(entry)
                if accepted:
                    sweep()
                answer = turn if accepted else {"refused": "settled"}
            else:
                answer = {"refused": not (queue.proceed(step["revision"]) if op == "continue" else queue.discard())}
            expected.append(dict(answer, journal=journal_text(queue.log)))
        result.append({"name": name, "steps": steps, "expected": expected})
    return {"journal": journal_text(queued), "scripts": result}


def comparison_fixture():
    labels = ["Baseline", "A", "B", "C"]
    cases = []
    for name, statuses, end, settled, share in [
        ("baselineRunning", ["running", "waiting", "waiting", "waiting"], None, 0, 0.125),
        ("partial", ["done", "done", "faulted", "running"], None, 3, 0.875),
        ("finished", ["done", "done", "unreadable", "done"], "finished", 4, 1.0),
        ("cancelled", ["done", "waiting", "waiting", "waiting"], "cancelled", 1, 0.25),
    ]:
        variants = [[label, float(i)] for i, (label, status) in enumerate(zip(labels, statuses)) if i and status == "done"]
        words = {"waiting": ("waiting", "wartet"), "running": ("running 50 %", "läuft 50 %"), "done": ("done", "fertig"), "faulted": ("failed", "fehlgeschlagen"), "unreadable": ("results unreadable", "Ergebnisse nicht lesbar")}
        heads = {None: ("Parametric runs", "Parameterläufe"), "finished": ("Parametric runs finished", "Parameterläufe abgeschlossen"), "cancelled": ("Parametric runs cancelled", "Parameterläufe abgebrochen")}
        percent = f"{100 * share:.0f}"
        cases.append({
            "name": name,
            "statuses": statuses,
            "end": end,
            "baseline": 0.0 if statuses[0] == "done" else None,
            "variants": variants if statuses[0] == "done" else [],
            "en": {"headline": f"{heads[end][0]}: {settled}/4, {percent} %", "status": [words[s][0] for s in statuses]},
            "de": {"headline": f"{heads[end][1]}: {settled}/4, {percent} %", "status": [words[s][1] for s in statuses]},
        })
    values = [[5.0, 2.0], [3.0, None], [8.0, 1.0], [3.0, 4.0]]
    rows = [[row[0], row[1] if row[1] is not None else None] + [0.0] * (FIGURES - 2) for row in values]
    rankings = []
    for sort in ["0", "0:desc", "1", "1:desc", "99", ""]:
        figure_text, _, direction = sort.partition(":")
        figure = int(figure_text) if figure_text.isdigit() and int(figure_text) < FIGURES else 0
        present = [i for i, row in enumerate(rows) if row[figure] is not None]
        order = sorted(present, key=lambda i: rows[i][figure], reverse=direction == "desc") + [i for i, row in enumerate(rows) if row[figure] is None]
        rankings.append({"sort": sort, "order": order})
    return {"labels": labels, "cases": cases, "figures": rows, "rankings": rankings}


FIXTURES = {
    "🧵️simulation-session/🎛️variation": variation_fixture,
    "🧵️simulation-session/🚦️run-queue": queue_fixture,
    "✏️editor/📊️results/🆚️parametric": comparison_fixture,
    "✏️editor/📊️results/🆚️parametric/🚂️driver": driver_fixture,
}

stale = []
for folder, build in FIXTURES.items():
    path = A / folder / "🧪️tests/🧫️fixtures/🔣️.json"
    text = json.dumps(build(), ensure_ascii=False, indent=1) + "\n"
    if "--check" in sys.argv:
        if not path.exists() or path.read_text(encoding="utf-8") != text:
            stale.append(folder)
    else:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    print(folder, len(text.encode()), "bytes")
sys.exit(f"stale fixtures: {stale}" if stale else 0)
