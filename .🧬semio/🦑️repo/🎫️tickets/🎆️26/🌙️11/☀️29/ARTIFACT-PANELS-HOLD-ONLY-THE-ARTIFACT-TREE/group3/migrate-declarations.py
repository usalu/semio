import re, sys, json

def match_paren(s, i):
    d = 0; q = False; k = i
    while k < len(s):
        c = s[k]
        if q:
            if c == '\\': k += 1
            elif c == '"': q = False
        elif c == '"': q = True
        elif c == '(' or c == '[' or c == '{': d += 1
        elif c == ')' or c == ']' or c == '}':
            d -= 1
            if d == 0: return k
        k += 1
    raise SystemExit("unbalanced")

def split_args(s):
    out = []; d = 0; q = False; cur = ""
    k = 0
    while k < len(s):
        c = s[k]
        if q:
            cur += c
            if c == '\\': k += 1; cur += s[k]
            elif c == '"': q = False
        elif c == '"': q = True; cur += c
        elif c in '([{': d += 1; cur += c
        elif c in ')]}': d -= 1; cur += c
        elif c == ',' and d == 0: out.append(cur); cur = ""
        else: cur += c
        k += 1
    if cur.strip(): out.append(cur)
    return out

def rewrite_ctor(block, cat, ids_helpers):
    def sub_call(text, name, repl):
        res = ""; pos = 0
        while True:
            m = re.search(name + r"\(", text[pos:])
            if not m: res += text[pos:]; break
            st = pos + m.start(); op = pos + m.end() - 1
            en = match_paren(text, op)
            args = split_args(text[op+1:en])
            res += text[pos:st] + repl(args) + text[en+1:en+1] 
            pos = en + 1
        return res
    block = sub_call(block, r"(?:semio_plugin::)?ActionDefinition::bounded_catalog",
        lambda a: "semio_plugin::CommandDefinition::bounded_catalog(%s, %s, \"%s\", %s)" % (a[0].strip(), a[1].strip(), cat, a[2].strip()))
    block = sub_call(block, r"(?:semio_plugin::)?ActionDefinition::new",
        lambda a: "semio_plugin::CommandDefinition::new(%s, %s, \"%s\", %s,%s)" % (a[0].strip(), a[1].strip(), cat, a[3].strip(), a[2].strip()))
    for h_old, h_new in ids_helpers.items():
        block = sub_call(block, h_old,
            lambda a, h_new=h_new: "%s(%s, %s, \"%s\", %s)" % (h_new, a[0].strip(), a[1].strip(), cat, a[2].strip()))
    block = re.sub(r"(?:semio_plugin::)?ActionDefinition \{", "semio_plugin::CommandDefinition {", block)
    return block

def main(path, spec):
    s = open(path, encoding="utf-8").read()
    helpers = spec.get("helpers", {})
    ids = spec["ids"]
    changed = []
    for i, (id_, cat) in enumerate(ids.items()):
        pos = 0
        while True:
            m = re.search(r"\.action_with\(", s[pos:])
            if not m: break
            st = pos + m.start(); op = pos + m.end() - 1
            en = match_paren(s, op)
            blk = s[op+1:en]
            fm = re.search(r'\(\s*"([^"]+)"', blk)
            if fm and fm.group(1) == id_:
                nb = rewrite_ctor(blk, cat, helpers)
                s = s[:st] + ".command(" + nb + s[en:]
                changed.append(id_)
                break
            pos = en
        for old, new in (("mutation", "mutation_command"), ("view_action", "view_command"), ("shell_action", "shell_command")):
            m = re.search(r'\.%s\(\s*"%s"\s*,' % (old, re.escape(id_)), s)
            if m:
                op = s.index("(", m.start()); en = match_paren(s, op)
                inner = s[op+1:en].rstrip()
                s = s[:m.start()] + "." + new + "(" + inner + ', "%s")' % cat + s[en+1:]
                changed.append(id_)
        s = re.sub(r'\.action_args\(\s*"%s"' % re.escape(id_), '.command_args("%s"' % id_, s)
    open(path, "w", encoding="utf-8").write(s)
    print("changed", changed)
    missing = [i for i in ids if i not in changed]
    if missing: print("MISSING", missing)

if __name__ == "__main__":
    main(sys.argv[1], json.loads(sys.argv[2]))
