"""🫧️ Independent Python oracle of the hysteresis of the reported headroom (standard library only): the report shows no headroom when a non-momentary refusal is read, when a momentary one has been read without a break for holdRefusalMilliseconds, or while a refusal that was reported is still inside holdAdmitMilliseconds of uninterrupted admission; a reading older than forgetAfterMilliseconds resets the memory. usage: 🐍️.py <schema.json> <vectors.json> prints {"cases": [[reported, ...], ...]}."""
import json, sys

rules = json.load(open(sys.argv[1]))["definitions"]["Policy"]["const"]
vectors = json.load(open(sys.argv[2]))


def run(steps):
    shown = None
    refusing_from = None
    admitting_from = None
    last_at = None
    out = []
    for step in steps:
        now, reading = step["atMs"], step["reading"]
        if last_at is not None and (now - last_at > rules["forgetAfterMilliseconds"] or now < last_at):
            shown = refusing_from = admitting_from = None
        last_at = now
        if reading == "admit":
            refusing_from = None
            if admitting_from is None:
                admitting_from = now
            if shown is not None and now - admitting_from >= rules["holdAdmitMilliseconds"]:
                shown = None
        else:
            admitting_from = None
            if refusing_from is None:
                refusing_from = now
            lasted = now - refusing_from >= rules["holdRefusalMilliseconds"]
            if shown is not None or reading not in rules["momentaryReasons"] or lasted:
                shown = reading
        out.append(shown if shown is not None else "admit")
    return out


print(json.dumps({"cases": [run(case["steps"]) for case in vectors["cases"]]}))
