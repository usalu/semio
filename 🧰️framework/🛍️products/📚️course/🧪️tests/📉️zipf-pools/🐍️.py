#!/usr/bin/env python3
"""📉️ Oracle of the Zipf-distributed question pools (design §3), in Python.

numpy's own ``MT19937`` bit generator, seeded through numpy's public legacy seeding (``RandomState(seed)`` runs
``init_genrand`` for a scalar seed) and read through ``random_raw``, is the stream every slot is drawn and every deck
is shuffled with. FNV-1a, the rejection-sampled uniform index, the Fisher–Yates shuffle, the weighted draw without
replacement and the variant of an attempt are written here from the design text only. The exact probability that a
slot is among the drawn ones is the sum over every ordered pick of ``draw`` slots of the product of weight over
remaining weight, in ``fractions.Fraction``; the oracle refuses to answer unless every slot is included in the
seeded sheets as often as that probability within 0.025. python-jsonschema's Draft 7 validator reads the normative
``🧬️schema/🔣️.json`` for the shape of the distribution.

@see https://numpy.org/doc/stable/reference/random/bit_generators/mt19937.html
@see https://docs.python.org/3/library/fractions.html
@see https://python-jsonschema.readthedocs.io/en/stable/validate/
@see ../🧫️fixtures/📉️zipf-pools/🔣️.json
@see ../🧫️fixtures/📉️zipf-pools/🧾️expected.json
"""

# region 🔖️Imports
import json
import os
from fractions import Fraction

import jsonschema
import numpy

from semio_repo_test import Adapter, Outcome

# endregion 🔖️Imports


# region 🔖️Reference
QUIZ = "shared://📉️zipf-pools/🔣️.json"
SELECTIONS = "shared://📉️zipf-pools/🧾️expected.json"
SCHEMA = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "🧬️schema", "🔣️.json")
CHALLENGES = ["easy", "medium", "hard", "expert"]
DEALS = 6000
TOLERANCE = 0.025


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


def weighted_sample(generator, weights, count):
    """⚖️ ``count`` distinct indices in pick order, each pick proportional to the weights left, located by ``next() / 2**32`` of the remaining total."""
    remaining = list(range(len(weights)))
    picked = []
    while len(picked) < count and remaining:
        target = generator.next() / 2**32 * sum(weights[index] for index in remaining)
        position = 0
        while position < len(remaining) - 1 and target >= weights[remaining[position]]:
            target -= weights[remaining[position]]
            position += 1
        picked.append(remaining.pop(position))
    return picked


def magnitudes(task):
    """📏️ The smallest magnitude of every slot: the absolute value of its sorting items."""
    values = {item["id"]: abs(item["value"]) for item in task["items"]}
    return [min(values[item] for item in slot) for slot in task["pool"]["slots"]]


def ranked(task):
    """🥇️ The slot indices by ascending smallest magnitude, ties by slot order."""
    smallest = magnitudes(task)
    return sorted(range(len(smallest)), key=lambda index: (smallest[index], index))


def deal(task, seed):
    """📉️ The ids of the variants a sheet of ``seed`` shows: ``draw`` slots by Zipf weight, one card of each deck, sorted."""
    pool = task["pool"]
    order = ranked(task)
    weights = [rank_weight(rank, pool["distribution"]["exponent"]) for rank in range(len(order))]
    picks = weighted_sample(Mt19937((seed ^ fnv1a32(task["id"] + ":zipf")) & 0xFFFFFFFF), weights, task["draw"])
    chosen = []
    for rank in picks:
        index = order[rank]
        deck = shuffle(Mt19937((seed >> 16) ^ fnv1a32("%s:%d" % (task["id"], index))), pool["slots"][index])
        chosen.append(deck[(seed & 0xFFFF) % len(deck)])
    return sorted(chosen)


def rank_weight(rank, exponent):
    """🏋️ The Zipf weight ``1 / (rank + 1) ** exponent`` of a zero-based rank."""
    return (rank + 1) ** -exponent


def inclusion(weights, draw):
    """🧮️ The exact probability that each index is among ``draw`` sequential weighted picks without replacement, over the exact rationals of the weights."""
    exact = [Fraction(weight) for weight in weights]
    total = sum(exact)
    reached = {0: Fraction(1)}
    for _ in range(draw):
        following = {}
        for mask, probability in reached.items():
            left = total - sum(exact[index] for index in range(len(exact)) if mask >> index & 1)
            for index in range(len(exact)):
                if not mask >> index & 1:
                    following[mask | 1 << index] = following.get(mask | 1 << index, Fraction(0)) + probability * exact[index] / left
        reached = following
    return [sum(probability for mask, probability in reached.items() if mask >> index & 1) for index in range(len(exact))]


def seed_of(index):
    """🌱️ ``runSeed("deal-<index>")``."""
    return fnv1a32("deal-%d" % index)


def tally(task):
    """🧮️ How often each slot is drawn over the seeded sheets, and the items of the lowest third and of the top decile dealt."""
    values = {item["id"]: item["value"] for item in task["items"]}
    ordered = sorted(values.values())
    lower_third = ordered[len(ordered) // 3 - 1]
    top_decile = ordered[len(ordered) - round(len(ordered) / 10)]
    slot_of = {item: index for index, slot in enumerate(task["pool"]["slots"]) for item in slot}
    slots = [0] * len(task["pool"]["slots"])
    low = top = 0
    for index in range(DEALS):
        for item in deal(task, seed_of(index)):
            slots[slot_of[item]] += 1
            low += 1 if values[item] <= lower_third else 0
            top += 1 if values[item] >= top_decile else 0
    return slots, low, top


def validator(definition):
    """🛡️ A Draft 7 validator of one ``$defs`` entry, resolving references inside the normative schema."""
    with open(SCHEMA, "r", encoding="utf-8") as handle:
        schema = json.load(handle)
    return jsonschema.Draft7Validator({**schema, "$ref": "#/$defs/%s" % definition})


def committed(ctx, uri):
    """🧫️ A committed document."""
    return json.loads(ctx.input_bytes(uri))


# endregion 🔖️Reference


# region 🔖️Handlers
def fixture_and_distribution(ctx):
    """🛡️ The fixture is accepted; a draw that leaves no slot undrawn, an exponent that is not positive and an unknown kind are rejected."""
    quiz = committed(ctx, QUIZ)
    check = validator("Quiz")
    task = quiz["tasks"][0]

    def pooled(draw, distribution):
        pool = {**task["pool"]}
        pool.pop("distribution")
        if distribution is not None:
            pool["distribution"] = distribution
        return {**quiz, "tasks": [{**task, "draw": draw, "pool": pool}]}

    cases = {
        "fixture": quiz,
        "draw equals the slot count": pooled(12, {"kind": "zipf", "exponent": 1.5}),
        "zero exponent": pooled(5, {"kind": "zipf", "exponent": 0}),
        "negative exponent": pooled(5, {"kind": "zipf", "exponent": -1}),
        "unknown kind": pooled(5, {"kind": "geometric", "exponent": 1}),
        "missing exponent": pooled(5, {"kind": "zipf"}),
    }
    produced = {}
    for name, document in cases.items():
        document_task = document["tasks"][0]
        leaves_slots = document_task["draw"] < len(document_task["pool"]["slots"])
        produced[name] = {"accepted": check.is_valid(document) and leaves_slots, "drawReported": not leaves_slots}
    return Outcome(produced)


def deterministic_deals(ctx):
    """🔁️ Two hundred seeds: five variants of five distinct slots each."""
    task = committed(ctx, QUIZ)["tasks"][0]
    slot_of = {item: index for index, slot in enumerate(task["pool"]["slots"]) for item in slot}
    produced = {}
    for index in range(200):
        items = deal(task, seed_of(index))
        slots = sorted(slot_of[item] for item in items)
        if len(items) != 5 or len(set(slots)) != 5:
            raise AssertionError("deterministic-deals/%d: %r is not five variants of five distinct slots" % (index, items))
        produced[str(index)] = {"items": items, "slots": slots}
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


def small_magnitudes_dominate(ctx):
    """🐭️ The lowest third of the items is the clear majority of the dealt items, the top decile under ten percent and still dealt."""
    task = committed(ctx, QUIZ)["tasks"][0]
    _, low, top = tally(task)
    dealt = DEALS * task["draw"]
    if not low / dealt > 0.5 or not top / dealt < 0.1 or not top > 0:
        raise AssertionError("small-magnitudes-dominate: %d of %d are low, %d are top" % (low, dealt, top))
    return Outcome({"low": low, "top": top, "dealt": dealt})


def exact_inclusion(ctx):
    """🎯️ Every slot is included as often as its exact probability says, within sampling error."""
    task = committed(ctx, QUIZ)["tasks"][0]
    order = ranked(task)
    weights = [rank_weight(rank, task["pool"]["distribution"]["exponent"]) for rank in range(len(order))]
    by_rank = inclusion(weights, task["draw"])
    if abs(sum(by_rank) - task["draw"]) > 1e-9:
        raise AssertionError("exact-inclusion: the probabilities sum to %s, not %d" % (float(sum(by_rank)), task["draw"]))
    slots, _, _ = tally(task)
    for rank, index in enumerate(order):
        if abs(slots[index] / DEALS - float(by_rank[rank])) >= TOLERANCE:
            raise AssertionError("exact-inclusion/slot %d: included %f of the time, exactly %f" % (index, slots[index] / DEALS, float(by_rank[rank])))
    return Outcome({"included": slots})


# endregion 🔖️Handlers


# region 🔖️Registration
def adapter():
    """🧭️ Oracle role only: numpy and python-jsonschema are the references, the TypeScript twin is judged against them."""
    return (
        Adapter("python")
        .oracle("fixture-and-distribution", fixture_and_distribution)
        .oracle("deterministic-deals", deterministic_deals)
        .oracle("committed-selections", committed_selections)
        .oracle("small-magnitudes-dominate", small_magnitudes_dominate)
        .oracle("exact-inclusion", exact_inclusion)
    )


# endregion 🔖️Registration
