"""🐍️ Independent reading of a ban list: which cases are refused, which rows of the real list name no path of the checkout, and which require a text their live file does not hold."""
import json
import os
import sys

request = json.load(sys.stdin)


def refused(case, rows):
    for row in rows:
        if case["file"] != row["path"] and not case["file"].startswith(row["path"] + "/"):
            continue
        allowed = row["allowed"]
        fits = (
            allowed != "never"
            and case["place"] in allowed["places"]
            and all(case["environment"].get(name) == value for name, value in allowed.get("withEnvironment", {}).items())
        )
        name, separator, why = case["environment"].get("SEMIO_TEST_FILE_SUPERVISED", "").partition(": ")
        supervised = bool(separator) and name == case["file"] and bool(why.strip())
        protected = "requiresText" not in row or row["requiresText"] in case["text"]
        return not ((fits or supervised) and protected)
    return False


def contained(selection, rows):
    """The banned entries a selection contains: for a folder the rows it holds or lies in, else the selected files that may not start."""
    if selection["kind"] == "folder":
        folder = selection["selection"] + "/"
        return [row["path"] for row in rows if (row["path"] + "/").startswith(folder) or folder.startswith(row["path"] + "/")]
    return [file for file in selection["files"] if refused({"file": file, "place": "testFile", "environment": {}, "text": ""}, rows)]


def rows_of(text):
    """The rows of a list that may be used (JSON of version 1 whose rows each hold a path, a reason in both languages and where the file is allowed), else None."""
    try:
        document = json.loads(text)
        fine = document["version"] == 1 and all(
            row["path"] and row["reason"]["en"] and row["reason"]["de"] and (row["allowed"] == "never" or row["allowed"]["places"])
            for row in document["rows"]
        )
        return document["rows"] if fine else None
    except (TypeError, KeyError, ValueError):
        return None


def together(pair):
    """Both lists at once: a file is refused when any matching row of either refuses it, and when neither list can be used."""
    lists = [rows_of(pair["live"]), rows_of(pair["builtIn"])]
    problems = lists.count(None)
    case = {"file": pair["file"], "place": pair["place"], "environment": {}, "text": pair["text"]}
    hits = [row for rows in lists if rows is not None for row in rows]
    return {"refused": problems == 2 or any(refused(case, [row]) for row in hits), "problems": problems}


def read(path):
    with open(path, encoding="utf-8") as handle:
        return handle.read()


print(json.dumps({
    "refused": [refused(case, request["rows"]) for case in request["cases"]],
    "selections": [contained(selection, request["selectionRows"]) for selection in request["selections"]],
    "pairs": [together(pair) for pair in request["pairs"]],
    "missing": [row["path"] for row in request["real"] if not os.path.exists(os.path.join(request["root"], row["path"]))],
    "unprotected": [row["path"] for row in request["real"] if "requiresText" in row and row["requiresText"] not in read(os.path.join(request["root"], row["path"]))],
}))
