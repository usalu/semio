"""🪪️ Independent model of the proof a retired lane store needs before it is removed."""
import json, sys

answers = []
for case in json.load(open(sys.argv[1], encoding="utf-8"))["cases"]:
    covered = {record["at"].split("/s/")[0].removesuffix(".checkout") for record in case["records"]}
    unknown = [name for name in case["extra"] if name != ".DS_Store"]
    states = [record["checkout"] for record in case["records"]]
    if unknown or not states or set(states) & {"broken", "unmounted", "other-volume", "behind-a-file"} or any(folder not in covered for folder in case["folders"]):
        answers.append("unproven")
    else:
        answers.append("present" if "present" in states else "gone")
data = json.load(open(sys.argv[1], encoding="utf-8"))
MOUNT_PLACES = ("/Volumes", "/mnt", "/media", "/run/media", "/net", "/Network")


def drive(path):
    return path[0].lower() if len(path) > 1 and path[1] == ":" and path[0].isalpha() else None


def unconnected(root, home):
    if drive(root):
        return drive(root) != drive(home)
    return root.startswith(("//", "\\\\")) or any(root == place or root.startswith(place + "/") for place in MOUNT_PLACES)


print(json.dumps({"proofs": answers, "places": [unconnected(row["root"], row["home"]) for row in data["places"]]}))
