import json
import re
import sys


def decide(case):
    if case["request"] != "remounting" or case["stage"] != "reserved" or case["retirement"]:
        return False
    images = case["images"]
    if any(not isinstance(row, dict) or not isinstance(row.get("system-entities"), list) or len(row["system-entities"]) > case["maximumEntities"] for row in images):
        return False
    matching = [row for row in images if row.get("image-path") == case["image"]]
    if len(matching) != 1:
        return False
    entities = matching[0]["system-entities"]
    names = [e.get("dev-entry") for e in entities if isinstance(e, dict)]
    if len(names) != len(entities) or any(not isinstance(n, str) or not re.fullmatch(r"/dev/disk\d+(?:s\d+)*", n) for n in names) or len(set(names)) != len(names):
        return False
    if any("mount-point" in e and e["mount-point"] != "" for e in entities):
        return False
    physical = [e for e in entities if e.get("content-hint") == "GUID_partition_scheme"]
    if len(physical) != 1 or not re.fullmatch(r"/dev/disk\d+", physical[0]["dev-entry"]):
        return False
    disks = {re.sub(r"(?:s\d+)+$", "", n) for n in names}
    for row in images:
        if row is matching[0]:
            continue
        for entity in row["system-entities"]:
            if not isinstance(entity, dict) or not isinstance(entity.get("dev-entry"), str) or not re.fullmatch(r"/dev/disk\d+(?:s\d+)*", entity["dev-entry"]) or re.sub(r"(?:s\d+)+$", "", entity["dev-entry"]) in disks or "mount-point" in entity and (not isinstance(entity["mount-point"], str) or entity["mount-point"] == case["root"] or entity["mount-point"].startswith(case["root"] + "/")):
                return False
    return True


with open(sys.argv[1], encoding="utf-8") as source:
    print(json.dumps([decide(case) for case in json.load(source)]))
