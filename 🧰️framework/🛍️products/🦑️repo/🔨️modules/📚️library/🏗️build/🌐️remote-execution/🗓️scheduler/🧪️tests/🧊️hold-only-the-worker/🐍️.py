"""🧊️ Independent model of what a restored operation does to the placement of a scheduler that took over: fresh work goes to any other machine at once (never to the machine that still owes the answer), and the restored operation stays pending while its worker is away, is resumed when the worker returns with the task, and is queued again when the worker returns without it or the grace ends.
Das unabhängige Modell der Platzierung nach der Übernahme der Operationstabelle."""
import json
import sys


def outcome(request, scenario):
    returns = scenario["returns"]
    return {
        "freshTakenBy": "other",
        "restored": {"never": "pending", "with-task": "resumed", "without-task": "queued"}[returns],
        "restoredAfterGrace": "resumed" if returns == "with-task" else "queued",
    }


if __name__ == "__main__":
    request = json.load(sys.stdin)
    json.dump([outcome(request, scenario) for scenario in request["scenarios"]], sys.stdout)
