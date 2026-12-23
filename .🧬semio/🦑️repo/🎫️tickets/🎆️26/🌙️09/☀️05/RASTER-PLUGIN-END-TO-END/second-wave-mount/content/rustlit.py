import re, glob, os
def skip(s, i):
    c = s[i]
    if s.startswith("//", i):
        j = s.find("\n", i); return len(s) if j < 0 else j
    if s.startswith("/*", i):
        return s.index("*/", i) + 2
    m = re.match(r'b?r(#*)"', s[i:i+12])
    if m and (i == 0 or not (s[i-1].isalnum() or s[i-1] == "_")):
        end = '"' + m.group(1); return s.index(end, i + len(m.group(0))) + len(end)
    if c == '"':
        j = i + 1
        while s[j] != '"': j += 2 if s[j] == "\\" else 1
        return j + 1
    if c == "'":
        m = re.match(r"'(\\[^']+|[^\\'])'", s[i:i+14])
        return i + len(m.group(0)) if m else i + 1
    return None
def block(s, open_at):
    """(end index of closing brace, [(start,end) of depth-1 comma separated items])"""
    depth = 0; i = open_at; items = []; start = open_at + 1
    while i < len(s):
        j = skip(s, i)
        if j is not None: i = j; continue
        c = s[i]
        if c in "{([": depth += 1
        elif c in "})]":
            depth -= 1
            if depth == 0:
                items.append((start, i)); return i, items
        elif c == "," and depth == 1:
            items.append((start, i)); start = i + 1
        i += 1
    raise ValueError("unbalanced")
def literals(s, name):
    for m in re.finditer(r"(?<![A-Za-z0-9_])" + name + r"\s*\{", s):
        line = s[s.rfind("\n", 0, m.start()) + 1:m.start()]
        if re.search(r"\b(struct|impl|enum|for|trait)\s*$", line) or re.search(r"->\s*(&\s*)?([A-Za-z_]+::)*$", line):
            continue
        yield m.end() - 1
def add_field(s, name, key, addition):
    changed = 0; report = []
    for open_at in reversed(list(literals(s, name))):
        end, items = block(s, open_at)
        texts = [s[a:b].strip() for a, b in items]
        if any(re.match(addition.split(":")[0] + r"\b", t) for t in texts): continue
        rest = [k for k, t in enumerate(texts) if t.startswith("..")]
        keyed = [k for k, t in enumerate(texts) if re.match(key + r"\s*(:|$)", t)]
        if keyed:
            a, b = items[keyed[0]]
            indent = re.match(r"\s*", s[a:b]).group(0)
            sep = indent if "\n" in indent else " "
            if b < end: s = s[:b+1] + sep + addition + "," + s[b+1:]
            else: s = s[:b].rstrip() + "," + sep + addition + s[b:]
            changed += 1
        elif rest:
            report.append("rest-only: " + s[open_at:open_at+120].replace("\n", " "))
        else:
            report.append("NO KEY: " + s[open_at:open_at+200].replace("\n", " "))
    return s, changed, report
