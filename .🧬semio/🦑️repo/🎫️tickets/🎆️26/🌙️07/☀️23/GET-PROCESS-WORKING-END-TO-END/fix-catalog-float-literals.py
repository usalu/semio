import re, sys, pathlib
# 🔢️ Rewrites bare integer literals in the f64 positions of `length(`/`parameter(` catalog helper calls and supplies a missing Angle unit.
F64 = {"length": [2, 3, 4, 5], "parameter": [2, 4, 5, 6]}
def split(arg_text):
    out, depth, cur, quote = [], 0, "", False
    for ch in arg_text:
        if ch == '"': quote = not quote
        if not quote:
            if ch in "([": depth += 1
            if ch in ")]": depth -= 1
            if ch == "," and depth == 0: out.append(cur); cur = ""; continue
        cur += ch
    out.append(cur); return out
def fix(text):
    result, i = [], 0
    for m in re.finditer(r'(?<![\w:])(length|parameter)\("', text):
        pass
    pos, out = 0, ""
    pat = re.compile(r'(?<![\w:.])(length|parameter)\(\"')
    while True:
        m = pat.search(text, pos)
        if not m: out += text[pos:]; break
        start = m.end() - 1
        depth, j, quote = 1, m.end() - 1 + 0, False
        j = m.end() - 1
        depth, quote = 0, False
        k = m.start() + len(m.group(1)) + 1
        d, q, e = 1, False, k
        while d:
            ch = text[e]
            if ch == '"': q = not q
            if not q:
                if ch == "(": d += 1
                elif ch == ")": d -= 1
            e += 1
        inner = text[k:e - 1]
        args = split(inner); name = m.group(1)
        if name == "parameter" and len(args) == 6: args.insert(3, " ParameterUnit::Angle")
        for idx in F64[name]:
            if idx < len(args) and re.fullmatch(r"\s*-?\d+\s*", args[idx]): args[idx] = args[idx].rstrip() + ".0" if not args[idx].endswith(" ") else args[idx]
        out += text[pos:m.start()] + name + "(" + ",".join(args) + ")"
        pos = e
    return out
for p in sys.argv[1:]:
    path = pathlib.Path(p); old = path.read_text(); new = fix(old)
    if new != old: path.write_text(new); print("fixed", p)
