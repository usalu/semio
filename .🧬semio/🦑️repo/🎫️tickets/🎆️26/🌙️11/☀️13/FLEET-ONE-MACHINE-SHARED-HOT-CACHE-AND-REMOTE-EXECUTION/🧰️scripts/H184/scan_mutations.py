#!/usr/bin/env python3
"""Independent oracle: lists every `#[derive(..Mutations..)]` aggregate of Rust sources with its `#[mutations(..)]` keys and variant count.
Usage: scan_mutations.py <root> <file-list.txt>   (JSON lines on stdout)"""
import json, re, sys

def lex(text):
    out, i, n = [], 0, len(text)
    while i < n:
        c = text[i]
        if c.isspace():
            i += 1
        elif text.startswith("//", i):
            j = text.find("\n", i)
            i = n if j < 0 else j
        elif text.startswith("/*", i):
            depth, i = 1, i + 2
            while i < n and depth:
                if text.startswith("/*", i): depth, i = depth + 1, i + 2
                elif text.startswith("*/", i): depth, i = depth - 1, i + 2
                else: i += 1
        elif c == 'r' and re.match(r'r#*"', text[i:i + 8]) or (c == 'b' and re.match(r'br#*"', text[i:i + 9])):
            m = re.match(r'b?r(#*)"', text[i:i + 12])
            end = '"' + m.group(1)
            j = text.find(end, i + m.end())
            j = n if j < 0 else j + len(end)
            out.append(("str", text[i:j])); i = j
        elif c == '"' or (c == 'b' and text.startswith('b"', i)):
            j = i + (2 if c == 'b' else 1)
            while j < n and text[j] != '"':
                j += 2 if text[j] == '\\' else 1
            out.append(("str", text[i:j + 1])); i = j + 1
        elif c == "'":
            m = re.match(r"'(\\.[^']*|[^\\'])'", text[i:i + 12])
            if m:
                out.append(("chr", m.group(0))); i += m.end()
            else:
                m = re.match(r"'[A-Za-z_][A-Za-z0-9_]*", text[i:])
                out.append(("life", m.group(0))); i += m.end()
        elif c.isalpha() or c == '_':
            m = re.match(r"[A-Za-z_][A-Za-z0-9_]*", text[i:])
            out.append(("id", m.group(0))); i += m.end()
        elif c.isdigit():
            m = re.match(r"[0-9][0-9A-Za-z_.]*", text[i:])
            out.append(("num", m.group(0))); i += m.end()
        else:
            out.append(("p", c)); i += 1
    return out

OPEN, CLOSE = "([{", ")]}"

def match(tok, i):
    depth = 0
    while i < len(tok):
        if tok[i][0] == "p":
            if tok[i][1] in OPEN: depth += 1
            elif tok[i][1] in CLOSE:
                depth -= 1
                if depth == 0: return i
        i += 1
    return len(tok) - 1

def split_top(tok, a, b):
    parts, cur, depth = [], [], 0
    for t in tok[a:b]:
        if t[0] == "p" and t[1] in OPEN: depth += 1
        if t[0] == "p" and t[1] in CLOSE: depth -= 1
        if t == ("p", ",") and depth == 0:
            parts.append(cur); cur = []
        else:
            cur.append(t)
    if cur: parts.append(cur)
    return parts

def scan(text):
    tok, found, i = lex(text), [], 0
    while i < len(tok):
        if tok[i] == ("p", "#") and i + 1 < len(tok) and tok[i + 1] == ("p", "["):
            attrs = []
            while i + 1 < len(tok) and tok[i] == ("p", "#") and tok[i + 1] == ("p", "["):
                e = match(tok, i + 1)
                attrs.append(tok[i + 2:e]); i = e + 1
            j = i
            while j < len(tok) and tok[j][1] in ("pub", "(", "crate", "super", "in", ")", "self"): j += 1
            if j < len(tok) and tok[j] in (("id", "enum"), ("id", "struct")) and j + 1 < len(tok):
                kind, name = tok[j][1], tok[j + 1][1]
                mut = False; keys = []; keys_order = []
                for a in attrs:
                    if a and a[0] == ("id", "derive"):
                        ids = [t[1] for t in a[1:] if t[0] == "id"]
                        if "Mutations" in ids: mut = True
                    if a and a[0] == ("id", "mutations") and len(a) > 1:
                        e = match(a, 1)
                        for part in split_top(a, 2, e):
                            if part and part[0][0] == "id":
                                keys.append(part[0][1])
                                val = "".join(t[1] for t in part[2:]) if len(part) > 2 else ""
                                keys_order.append((part[0][1], val))
                if mut:
                    variants = 0
                    k = j + 2
                    while k < len(tok) and tok[k] != ("p", "{") and tok[k] != ("p", ";"): k += 1
                    if kind == "enum" and k < len(tok) and tok[k] == ("p", "{"):
                        e = match(tok, k)
                        for part in split_top(tok, k + 1, e):
                            stripped, d = [], 0
                            q = 0
                            while q < len(part):
                                if part[q] == ("p", "#") and q + 1 < len(part) and part[q + 1] == ("p", "["):
                                    q = match(part, q + 1) + 1
                                else: break
                            if q < len(part): variants += 1
                    found.append({"name": name, "kind": kind, "keys": sorted(set(keys)), "values": dict(keys_order), "variants": variants})
            continue
        i += 1
    return found

if __name__ == "__main__":
    root, listing = sys.argv[1], sys.argv[2]
    for line in open(listing, encoding="utf8"):
        path = line.rstrip("\n")
        if not path: continue
        try:
            text = open(root + "/" + path, encoding="utf8").read()
        except Exception:
            continue
        for item in scan(text):
            item["file"] = path
            print(json.dumps(item, ensure_ascii=False))
