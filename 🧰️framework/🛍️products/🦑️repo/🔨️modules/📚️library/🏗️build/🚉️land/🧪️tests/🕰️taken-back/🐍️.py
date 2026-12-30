"""🐍️ Independent reading of the taken-back rule (standard library only): reads {"window", "paths":[{"path","staged","live","records":[{"landing","before","after"}]}]} on stdin, prints the findings."""
import json, re, sys

WORD = re.compile(r"\w")


def lines(text, least):
    return [] if text is None else [line for line in text.split("\n") if len(line.strip()) >= least and WORD.search(line)]


def judge(row, least):
    staged, live = set(lines(row["staged"], least)), set(lines(row["live"], least))
    found, records = [], row["records"]
    for index, record in enumerate(records):
        after = record["after"] if "after" in record else (records[index + 1]["before"] if index + 1 < len(records) else row["live"])
        before, then = lines(record["before"], least), lines(after, least)
        was, now = set(before), set(then)
        back = [line for line in before if line not in now and line not in live and line in staged]
        missing = [line for line in then if line not in was and line in live and line not in staged]
        if missing:
            found.append({"path": row["path"], "landing": record["landing"], "kind": "taken-back" if back else "extended", "back": sorted(set(back)), "missing": sorted(set(missing))})
    return found


def generated(case):
    roots = [root["path"] for contract in case["contracts"].values() for root in contract["outputRoots"]]
    def matches(path, pattern):
        return path == pattern or (pattern.startswith("**/") and path.endswith(pattern[2:]))
    return [path for path in case["paths"] if any(path == root or path.startswith(root + "/") for root in roots) or any(matches(path, pattern) for pattern in case["also"])]


document = json.load(sys.stdin)
if "generated" in document:
    print(json.dumps(generated(document["generated"]), ensure_ascii=False))
    sys.exit(0)
print(json.dumps([finding for row in document["paths"] for finding in judge(row, document["leastCharacters"])], ensure_ascii=False))
