import hashlib, json, os, shutil, sys, glob, re
R = "/Users/ueli/Documents/semio"
B = R + "/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated/schema-merge-backup"
W = " \t\r\n"

def skip(t, i):
    while i < len(t) and t[i] in W: i += 1
    return i

def value(t, i):
    i = skip(t, i); c = t[i]
    if c == "{":
        members, j = [], skip(t, i + 1)
        if t[j] == "}": return ("obj", i, j + 1, members)
        while True:
            j = skip(t, j); ks, ke = j, string_end(t, j); key = json.loads(t[ks:ke]); j = skip(t, ke) + 1
            v = value(t, j); members.append((key, ks, v)); j = skip(t, v[2])
            if t[j] == ",": j += 1; continue
            return ("obj", i, j + 1, members)
    if c == "[":
        items, j = [], skip(t, i + 1)
        if t[j] == "]": return ("arr", i, j + 1, items)
        while True:
            v = value(t, j); items.append(v); j = skip(t, v[2])
            if t[j] == ",": j += 1; continue
            return ("arr", i, j + 1, items)
    if c == '"': e = string_end(t, i); return ("lit", i, e, None)
    m = re.compile(r"-?\d+(\.\d+)?([eE][+-]?\d+)?|true|false|null").match(t, i)
    return ("lit", i, m.end(), None)

def string_end(t, i):
    j = i + 1
    while t[j] != '"': j += 2 if t[j] == "\\" else 1
    return j + 1

def at(t, path):
    v = value(t, 0)
    for k in [p for p in path.split("/") if p]:
        v = v[3][int(k)] if v[0] == "arr" else next(m[2] for m in v[3] if m[0] == k)
    return v

def member(t, path, key):
    v = at(t, path)
    return next(m for m in v[3] if m[0] == key)

def indent_of(t, pos):
    s = t.rfind("\n", 0, pos) + 1
    return t[s:pos] if not t[s:pos].strip() else re.match(r"[ \t]*", t[s:]).group(0)

def reindent(text, old, new):
    return text.replace("\n" + old, "\n" + new) if old != new else text

def insert_member(live, lost, path, key, after=None):
    lv, ov = at(live, path), at(lost, path)
    ks, v = next((m[1], m[2]) for m in ov[3] if m[0] == key)
    text = lost[ks:v[2]]
    members = lv[3]
    last = members[-1][2]
    multiline = "\n" in live[lv[1]:lv[2]]
    if multiline:
        ind = indent_of(live, members[-1][1]); oind = indent_of(lost, ks)
        text = reindent(text, oind, ind)
        pos = last[2]
        return live[:pos] + ",\n" + ind + text + live[pos:]
    pos = last[2]
    return live[:pos] + ", " + text + live[pos:]

def append_item(live, lost, path, item):
    lv = at(live, path); ov = at(lost, path)
    j = next(v for v in ov[3] if lost[v[1]:v[2]] == json.dumps(item, ensure_ascii=False))
    text = lost[j[1]:j[2]]; last = lv[3][-1]; pos = last[2]
    if "\n" in live[lv[1]:lv[2]]:
        ind = indent_of(live, last[1]); return live[:pos] + ",\n" + ind + text + live[pos:]
    return live[:pos] + ", " + text + live[pos:]

def run(rel, hlcprefix, ops, dry=False):
    lp = sorted(glob.glob(f"{R}/.cache/f/lost/{hlcprefix}*/{rel}"))[0]
    lp = lp if os.path.isfile(lp) else None
    live = open(f"{R}/{rel}", encoding="utf-8").read(); lost = open(lp, encoding="utf-8").read()
    out = live
    for op in ops:
        if op[0] == "member": out = insert_member(out, lost, op[1], op[2])
        elif op[0] == "item": out = append_item(out, lost, op[1], op[2])
    json.loads(out)
    if dry: return out
    os.makedirs(B, exist_ok=True)
    name = hashlib.sha256(rel.encode()).hexdigest()[:12] + ".json"
    if not os.path.exists(B + "/" + name): shutil.copyfile(f"{R}/{rel}", B + "/" + name)
    cur = open(f"{R}/{rel}", encoding="utf-8").read()
    assert cur == live, "file changed under us"
    with open(f"{R}/{rel}", "w", encoding="utf-8") as f: f.write(out)
    print("merged", rel[-60:], "backup", name)
    return out
