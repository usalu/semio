"""🚷️ Independent model of the cool-downs of one worker: a kind cause closes only the kind of work that was refused until its capped back-off ends, whatever the machine reports meanwhile; a worker cause closes every kind until it ends or a later report revalidates it.
Das unabhängige Modell der Sperrzeiten eines Workers."""
import json
import sys


def answers(vectors):
    policy, rows, seen = vectors["policy"], {}, []
    for step in vectors["steps"]:
        now, act = step["at"], step["do"]
        if act == "refuse":
            scope = vectors["scopes"][step["cause"]]
            key = (step["cause"], step["kind"] if scope == "kind" else None)
            before = rows.get(key)
            streak = before["streak"] + 1 if before and now < before["until"] + before["length"] else 1
            length = min(policy["maximumSeconds"], policy["baseSeconds"] * policy["factor"] ** max(0, streak - 1))
            if scope == "kind":
                length = min(length, policy["kindMaximumSeconds"])
            rows[key] = {"start": now, "until": now + length, "length": length, "streak": streak}
        elif act == "succeed":
            for (_, kind), row in rows.items():
                if kind in (None, step["kind"]):
                    row["streak"] = 0
        elif act == "report":
            for key in [key for key, row in rows.items() if key[1] is None and now < row["until"] and now - row["start"] >= policy["revalidateSeconds"]]:
                del rows[key]
        else:
            seen.append(not any(now < row["until"] and kind in (None, step["kind"]) for (_, kind), row in rows.items()))
    return seen


if __name__ == "__main__":
    json.dump(answers(json.load(sys.stdin)), sys.stdout)
