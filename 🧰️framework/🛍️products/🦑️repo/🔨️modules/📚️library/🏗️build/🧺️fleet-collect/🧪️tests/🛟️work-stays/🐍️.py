"""🐍️ An independent reading of how a path meets a folder of somebody's work: inside it, holding it, or neither."""
import json, re, sys
given = json.load(sys.stdin); places = [[given["root"], *place.split("/")] for place in given["places"]]; answers = []
for path in given["paths"]:
    parts = [part for part in re.split(r"[\\/]+", path) if part not in ("", ".")]; answer = None
    for place in places:
        text, wanted = "\0" + "\0".join(parts) + "\0", "\0" + "\0".join(place) + "\0"
        if wanted in text: answer = "inside"
        elif answer is None and any(parts[-n:] == place[:n] for n in range(1, len(place))): answer = "holds"
    answers.append(answer)
json.dump(answers, sys.stdout)
