#!/usr/bin/env python3
"""🧺️ Oracle of the balanced question pools (design §3), in Python.

numpy's own ``MT19937`` bit generator, seeded through numpy's public legacy seeding (``RandomState(seed)`` runs
``init_genrand`` for a scalar seed) and read through ``random_raw``, is the stream every deck is shuffled with. FNV-1a,
the rejection-sampled uniform index, the Fisher–Yates shuffle, the seed of a pooled run and the variant of an attempt
are written here from the design text only. python-jsonschema's Draft 7 validator reads the normative
``🧬️schema/🔣️.json`` and judges the bounds of ``pool.seconds`` and the shape of every quiz; that every item sits in
exactly one known slot is a rule of the design no schema states, restated beside it.

@see https://numpy.org/doc/stable/reference/random/bit_generators/mt19937.html
@see https://python-jsonschema.readthedocs.io/en/stable/validate/
@see ../🧫️fixtures/🧺️balanced-pools/🔣️.json
@see ../🧫️fixtures/🧺️balanced-pools/🧾️expected.json
@see ../🧫️fixtures/🧺️balanced-pools/🩺️validation.json
"""

# region 🔖️Imports
import json
import os

import jsonschema
import numpy

from semio_repo_test import Adapter, Outcome

# endregion 🔖️Imports


# region 🔖️Reference
QUIZ = "shared://🧺️balanced-pools/🔣️.json"
TIMING = "shared://🧺️balanced-pools/🩺️validation.json"
SELECTIONS = "shared://🧺️balanced-pools/🧾️expected.json"
SCHEMA = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "🧬️schema", "🔣️.json")
CHALLENGES = ["easy", "medium", "hard", "expert"]
HIGH = 123 << 16
CODES = {"minimum": "below-minimum", "maximum": "value-invalid"}


def fnv1a32(text):
    """#️⃣ FNV-1a 32-bit over the UTF-8 bytes of ``text``."""
    value = 2166136261
    for byte in text.encode("utf-8"):
        value = ((value ^ byte) * 16777619) & 0xFFFFFFFF
    return value


class Mt19937:
    """🌀️ numpy's MT19937 seeded with ``init_genrand(seed)``, read one tempered word at a time."""

    def __init__(self, seed):
        """🔑️ Seeds the generator with ``init_genrand(seed)`` through numpy's legacy seeding."""
        state = numpy.random.RandomState(seed).get_state()
        self.generator = numpy.random.MT19937()
        self.generator.state = {"bit_generator": "MT19937", "state": {"key": state[1], "pos": state[2]}}

    def next(self):
        """🔢️ The next tempered u32."""
        return int(self.generator.random_raw())


def uniform(generator, bound):
    """🎯️ Rejection-sampled index in ``[0, bound)``; ``bound == 1`` draws nothing."""
    if bound == 1:
        return 0
    limit = 2**32 - (2**32 % bound)
    drawn = generator.next()
    while drawn >= limit:
        drawn = generator.next()
    return drawn % bound


def shuffle(generator, items):
    """🃏️ Fisher–Yates from the end on a copy."""
    shuffled = list(items)
    for index in range(len(shuffled) - 1, 0, -1):
        other = uniform(generator, index + 1)
        shuffled[index], shuffled[other] = shuffled[other], shuffled[index]
    return shuffled


def deal(task, seed):
    """🧺️ The ids of the variants a sheet of ``seed`` shows: the attempt-th card of the deck of every slot, sorted."""
    attempt = seed & 0xFFFF
    chosen = []
    for index, slot in enumerate(task["pool"]["slots"]):
        deck = shuffle(Mt19937((seed >> 16) ^ fnv1a32("%s:%d" % (task["id"], index))), slot)
        chosen.append(deck[attempt % len(deck)])
    return sorted(chosen)


def seconds(task, challenge):
    """⏱️ The seconds a challenge allows for the pooled question: the pool's budget where it is timed, none otherwise."""
    return task["pool"]["seconds"] if challenge == "expert" else None


def validator(definition):
    """🛡️ A Draft 7 validator of one ``$defs`` entry, resolving references inside the normative schema."""
    with open(SCHEMA, "r", encoding="utf-8") as handle:
        schema = json.load(handle)
    return jsonschema.Draft7Validator({**schema, "$ref": "#/$defs/%s" % definition})


def partitions(quiz):
    """🧩️ Whether every item of every pooled task sits in exactly one slot and every slot names known items — the rule no schema states."""
    for task in quiz["tasks"]:
        if "pool" not in task:
            continue
        named = [item for slot in task["pool"]["slots"] for item in slot]
        if sorted(named) != sorted(item["id"] for item in task["items"]):
            return False
    return True


def committed(ctx, uri):
    """🧫️ A committed document."""
    return json.loads(ctx.input_bytes(uri))


# endregion 🔖️Reference


# region 🔖️Handlers
def pooled_timing(ctx):
    """⏲️ The schema's complaints about ``pool.seconds`` at every committed duration, as the codes of the design."""
    pool_check = validator("QuestionPool")
    quiz = committed(ctx, QUIZ)
    produced = {}
    for vector in committed(ctx, TIMING):
        pool = {**quiz["tasks"][0]["pool"], "seconds": vector["seconds"]}
        issues = [{"path": "/tasks/0/pool" + "".join("/%s" % part for part in error.absolute_path), "code": CODES[error.validator]} for error in pool_check.iter_errors(pool)]
        keywords = [error.validator for error in pool_check.iter_errors(pool)]
        if issues != vector["issues"] or (keywords[0] if keywords else None) != vector["keyword"]:
            raise AssertionError("pooled-timing/%s: the schema says %r (%r), the committed vector says %r (%r)" % (vector["id"], issues, keywords, vector["issues"], vector["keyword"]))
        produced[vector["id"]] = issues
    return Outcome(produced)


def rotation(ctx):
    """🔁️ Eight attempts at every challenge: one variant per slot, no repeat in the first four, the fifth repeats the first."""
    task = committed(ctx, QUIZ)["tasks"][0]
    produced = {}
    for challenge in CHALLENGES:
        attempts = [{"attempt": attempt, "items": deal(task, HIGH | attempt), "seconds": seconds(task, challenge)} for attempt in range(8)]
        first_four = [item for entry in attempts[:4] for item in entry["items"]]
        if len(set(first_four)) != len(first_four) or attempts[4]["items"] != attempts[0]["items"]:
            raise AssertionError("rotation/%s: the first four attempts repeat an item or the fifth is not the first" % challenge)
        produced[challenge] = attempts
    return Outcome(produced)


def committed_selections(ctx):
    """📌️ Every committed seed dealt at every challenge, which must be the committed selection."""
    task = committed(ctx, QUIZ)["tasks"][0]
    produced = {}
    for vector in committed(ctx, SELECTIONS):
        items = deal(task, vector["seed"])
        if items != vector["items"]:
            raise AssertionError("committed-selections/%d: the reference deals %r, the committed selection is %r" % (vector["seed"], items, vector["items"]))
        produced[str(vector["seed"])] = {challenge: items for challenge in CHALLENGES}
    return Outcome(produced)


def replacement_runs(ctx):
    """🔄️ Four starts of one learner: the low bits count the starts, the high bits come from ``learner:quiz``, every earlier run is voided."""
    quiz = committed(ctx, QUIZ)
    task = quiz["tasks"][0]
    learner = "a" * 32
    high = (fnv1a32("%s:%s" % (learner, quiz["id"])) >> 16) << 16
    runs = []
    for attempt in range(4):
        seed = high | attempt
        challenge = "medium" if attempt % 2 == 0 else "hard"
        runs.append({"seed": seed, "challenge": challenge, "items": deal(task, seed), "status": "voided" if attempt < 3 else "open"})
    named = [item for run in runs for item in run["items"]]
    if len(set(named)) != len(named):
        raise AssertionError("replacement-runs: an item repeats within the four attempts")
    return Outcome({"runs": runs})


def delivered_draw(ctx):
    """📮️ The high bits of a delivered run come from the hash of the origin learner and the quiz, not from the holder's."""
    quiz = committed(ctx, QUIZ)
    drawn = fnv1a32("%s:%s" % ("b" * 32, quiz["id"])) >> 16
    holder = fnv1a32("%s:%s" % ("c" * 32, quiz["id"])) >> 16
    return Outcome({"high": drawn, "ofHolder": drawn == holder})


def slot_membership(ctx):
    """🧩️ The fixture is accepted and every pool that repeats, invents or drops an item is rejected."""
    quiz = committed(ctx, QUIZ)
    check = validator("Quiz")

    def pooled(slots):
        return {**quiz, "tasks": [{**quiz["tasks"][0], "pool": {"seconds": 300, "slots": slots}}]}

    cases = {"fixture": quiz, "repeated item": pooled([["tiny-a"], ["tiny-a"]]), "unknown item": pooled([["ghost"], ["large-a"]]), "item left out": pooled([["tiny-a"], ["large-a"]])}
    return Outcome({name: {"accepted": check.is_valid(document) and partitions(document)} for name, document in cases.items()})


# endregion 🔖️Handlers


# region 🔖️Registration
def adapter():
    """🧭️ Oracle role only: numpy and python-jsonschema are the references, the TypeScript twin is judged against them."""
    return (
        Adapter("python")
        .oracle("pooled-timing", pooled_timing)
        .oracle("rotation", rotation)
        .oracle("committed-selections", committed_selections)
        .oracle("replacement-runs", replacement_runs)
        .oracle("delivered-draw", delivered_draw)
        .oracle("slot-membership", slot_membership)
    )


# endregion 🔖️Registration
