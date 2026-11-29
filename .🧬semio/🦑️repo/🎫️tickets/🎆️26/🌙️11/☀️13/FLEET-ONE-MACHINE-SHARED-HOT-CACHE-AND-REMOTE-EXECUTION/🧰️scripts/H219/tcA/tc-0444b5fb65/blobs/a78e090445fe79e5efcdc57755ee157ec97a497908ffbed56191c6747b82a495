#!/usr/bin/env python3
"""Independent oracle of who may clear the local outputs of a ticket, written from the rule in words and not from the TypeScript.
Usage: 🐍️.py gen N SEED > cases.json   (random actors, tickets and writers with the expected refusal code or null)"""
import json, random, sys

WORKER = "local-output-worker"


def refusal(actor, ticket, writers):
    if actor == WORKER:
        return "worker-plan-only" if ticket is not None else None
    elif actor.startswith("ticket-close:") or actor.startswith("owner:"):
        prefix = "ticket-close:" if actor.startswith("ticket-close:") else "owner:"
        if actor[len(prefix):] != ticket:
            return "foreign-ticket"
        verdict = "ticket-close" if prefix == "ticket-close:" else "owner"
    else:
        return "foreign-actor"
    if writers and verdict != "owner":
        return "writers-live"
    return None


def gen(n, seed):
    rnd = random.Random(seed)
    tickets = ["26/11/22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END", "26/07/23/GET-PROCESS-WORKING-END-TO-END", "26/11/13/FLEET"]
    out = []
    for _ in range(n):
        ticket = rnd.choice(tickets)
        other = rnd.choice(tickets)
        actor = rnd.choice([WORKER, "workspace-cleanup", "ticket-close:" + ticket, "ticket-close:" + other, "owner:" + ticket, "owner:" + other, "agent", "ticket-close:"])
        writers = rnd.choice([[], [], [4242], [11, 12]])
        out.append({"ticket": ticket, "actor": actor, "writers": writers, "expected": refusal(actor, ticket, writers)})
    return out


if sys.argv[1] == "gen":
    print(json.dumps(gen(int(sys.argv[2]), int(sys.argv[3]))))
