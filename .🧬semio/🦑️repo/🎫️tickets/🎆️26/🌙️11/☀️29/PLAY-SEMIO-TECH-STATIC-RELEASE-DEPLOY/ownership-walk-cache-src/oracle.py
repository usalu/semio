import copy, hashlib, json, re, sqlite3, sys

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
protocol = json.load(open(sys.argv[2], encoding="utf-8"))["$defs"]["Protocol"]["const"]
ORDER = protocol["keyOrder"]
KEYS = set(ORDER) | {"producerSha256"}


def canon(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def seal(body):
    return {**body, "sha256": hashlib.sha256(canon(body).encode("utf-8")).hexdigest()}


def merge(base, patch):
    out = copy.deepcopy(base)
    for name, value in (patch or {}).items():
        out[name] = value
    return out


def stored(case):
    kind = case["stored"]
    if kind == "absent":
        return None
    base = fixture["base"]
    body = {"version": 1, "purpose": "verified-dependency-walk", "key": copy.deepcopy(base["key"]), "result": copy.deepcopy(base["result"])}
    if kind == "corrupt-schema":
        body["key"]["extra"] = 1
    if kind == "corrupt-bindings":
        body["result"]["bindings"] = body["result"]["bindings"][:1]
    if kind == "corrupt-receipts":
        body["result"]["receipts"] = body["result"]["receipts"][:1]
    record = seal(body)
    if kind == "corrupt-seal":
        record["result"]["counts"]["paths"] += 1
    text = json.dumps(record, ensure_ascii=False)
    return text[:-9] if kind == "corrupt-json" else text


def valid(text):
    try:
        record = json.loads(text)
    except ValueError:
        return None
    if not isinstance(record, dict) or set(record) != {"version", "purpose", "key", "result", "sha256"}:
        return None
    if record["version"] != 1 or record["purpose"] != "verified-dependency-walk" or set(record["key"]) != KEYS:
        return None
    body = {name: value for name, value in record.items() if name != "sha256"}
    if seal(body)["sha256"] != record["sha256"]:
        return None
    result = record["result"]
    scopes = {row["scope"] for row in result["receipts"]}
    linked = {row["scope"] for row in result["bindings"]}
    if not set(result["required"]) <= scopes or not set(result["required"]) <= linked or record["key"]["scope"] not in result["required"]:
        return None
    return record


def verdict(case):
    base = fixture["base"]
    text = stored(case)
    if text is None:
        return {"status": "miss", "reason": "absent"}
    record = valid(text)
    if record is None:
        return {"status": "miss", "reason": "corrupt"}
    live = case.get("live", {})
    key = merge(base["key"], live.get("key"))
    database = sqlite3.connect(":memory:")
    columns = ",".join(name + " text" for name in ORDER)
    database.execute("create table stored(" + columns + ")")
    database.execute("create table live(" + columns + ")")
    marks = ",".join("?" for _ in ORDER)
    database.execute("insert into stored values(" + marks + ")", [canon(record["key"][name]) for name in ORDER])
    database.execute("insert into live values(" + marks + ")", [canon(key[name]) for name in ORDER])
    row = database.execute("select " + ",".join("stored." + name + " = live." + name for name in ORDER) + " from stored, live").fetchone()
    for name, same in zip(ORDER, row):
        if not same:
            return {"status": "miss", "reason": name}
    if live.get("producer", base["live"]["producer"]) != record["key"]["producerSha256"]:
        return {"status": "miss", "reason": "producer"}
    ready = merge(base["live"]["ready"], live.get("ready"))
    for item in record["result"]["receipts"]:
        if ready.get(item["scope"]) != item["fingerprint"]:
            return {"status": "miss", "reason": "ready"}
    links = merge(base["live"]["bindings"], live.get("bindings"))
    for item in record["result"]["bindings"]:
        if links.get(item["scope"]) != item["observationSha256"]:
            return {"status": "miss", "reason": "bindings"}
    return {"status": "hit"}


def uncovered(rows, roots, excluded):
    roots, excluded = set(roots), {name.lower() for name in excluded}
    count = 0
    for path, directory in rows:
        parts = [part for part in re.split(r"[\\/]+", path) if part not in ("", ".")]
        outside = ".." in parts or any(part.lower() in excluded for part in parts)
        if outside or (parts and parts[0] not in roots and (len(parts) > 1 or directory)):
            count += 1
    return count


coverage = fixture["coverage"]
print(json.dumps({
    "verdicts": {case["name"]: verdict(case) for case in fixture["cases"]},
    "coverage": {case["name"]: uncovered(case["rows"], coverage["roots"], coverage["excluded"]) for case in coverage["cases"]},
}, ensure_ascii=False))
