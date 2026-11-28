import copy, glob, json, os
ART = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts"
FILES = ("before", "after", "mutation", "diff", "outcome")
def path(case, name): return f"{case}/🔣️.{name}.json"
def load(case, name): return json.load(open(path(case, name)))
def save(case, name, value):
    with open(path(case, name), "w", encoding="utf-8", newline="\n") as out:
        out.write(json.dumps(value, indent=2, ensure_ascii=False) + "\n")
def cases(artifact):
    root = os.path.join(ART, artifact)
    return sorted(set(glob.glob(root + "/**/🧬️mutations/*/✅apply", recursive=True)))
def row_ids(value, out=None):
    out = set() if out is None else out
    if isinstance(value, dict):
        for key, child in value.items():
            if key == "id" and isinstance(child, str): out.add(child)
            else: row_ids(child, out)
    elif isinstance(value, list):
        for child in value: row_ids(child, out)
    return out
def references(payload, root_keys, depth=0, out=None, introduced=None):
    out = [] if out is None else out
    introduced = set() if introduced is None else introduced
    if isinstance(payload, dict):
        for key, child in payload.items():
            if isinstance(child, str):
                norm = key.replace("_", "").lower()
                if key == "id" and depth == 0: out.append((key, child))
                elif key == "id": introduced.add(child)
                elif (key.endswith("Id") or key.endswith("_id")) and not (norm.startswith("new") and (norm[3:] == "id" or norm[3:] in root_keys)): out.append((key, child))
            else:
                references(child, root_keys, depth + 1, out, introduced)
    elif isinstance(payload, list):
        for child in payload: references(child, root_keys, depth + 1, out, introduced)
    return out, introduced
def dangling(case, skip=()):
    before = load(case, "before"); mutation = load(case, "mutation")
    known = row_ids(before); root = {k.replace("_", "").lower() for k in before}
    refs, introduced = references({k: v for k, v in mutation.items() if k != "mutation"}, root)
    return [(k, v) for k, v in refs if v and k not in skip and v not in known and v not in introduced]
def arrays_holding(doc, wanted, out=None):
    out = [] if out is None else out
    if isinstance(doc, dict):
        for key, child in doc.items(): arrays_holding(child, wanted, out)
    elif isinstance(doc, list):
        for child in doc:
            if isinstance(child, dict) and child.get("id") == wanted: out.append(doc)
        for child in doc: arrays_holding(child, wanted, out)
    return out
def replace_string(value, old, new):
    if isinstance(value, dict): return {k: replace_string(v, old, new) for k, v in value.items()}
    if isinstance(value, list): return [replace_string(v, old, new) for v in value]
    return new if value == old else value
def clone_into(doc, source_id, new_id):
    for array in arrays_holding(doc, source_id):
        row = copy.deepcopy(next(r for r in array if isinstance(r, dict) and r.get("id") == source_id)); row["id"] = new_id; array.append(row)
