import json, sys

def decide(observations, attempts):
    moved = False
    for index, observation in enumerate(observations):
        if index >= attempts:
            break
        if observation == "stable":
            return {"outcome": "stable", "used": index + 1}
        if observation == "absent":
            return {"outcome": "absent", "used": index + 1}
        if observation == "moved":
            moved = True
    used = min(len(observations), attempts)
    if used < attempts:
        return {"outcome": "retry", "used": used}
    return {"outcome": "churned" if moved else "lost", "used": used}

cases = json.load(open(sys.argv[1], encoding="utf-8"))["cases"]
print(json.dumps([decide(row["observations"], row["attempts"]) for row in cases]))
