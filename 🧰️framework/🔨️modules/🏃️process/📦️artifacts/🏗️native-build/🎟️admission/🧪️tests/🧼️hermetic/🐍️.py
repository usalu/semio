import json
import os
import re
import sys


def mask(text, strings):
    chars = list(text)
    n = len(text)

    def blank(a, b):
        for k in range(a, min(b, n)):
            if chars[k] != "\n":
                chars[k] = " "

    def template(j):
        while j < n:
            ch = text[j]
            if ch == "\\":
                blank(j, j + 2) if strings else None
                j += 2
                continue
            if ch == "`":
                return j + 1
            if text[j:j + 2] == "${":
                k, depth = j + 2, 1
                while k < n and depth > 0:
                    c2 = text[k]
                    if c2 == "{":
                        depth += 1
                        k += 1
                    elif c2 == "}":
                        depth -= 1
                        k += 1
                    elif c2 == "`":
                        k = template(k + 1)
                    elif c2 in "'\"":
                        q = k + 1
                        while q < n and text[q] != c2:
                            if text[q] == "\\":
                                q += 1
                            q += 1
                        if strings:
                            blank(k, q + 1)
                        k = q + 1
                    else:
                        k += 1
                j = k
                continue
            if strings:
                blank(j, j + 1)
            j += 1
        return j

    i = 0
    while i < n:
        c = text[i]
        if text[i:i + 2] == "//":
            j = text.find("\n", i)
            j = n if j < 0 else j
            blank(i, j)
            i = j
        elif text[i:i + 2] == "/*":
            j = text.find("*/", i + 2)
            j = n if j < 0 else j + 2
            blank(i, j)
            i = j
        elif c in "'\"":
            j = i + 1
            while j < n and text[j] != c and text[j] != "\n":
                if text[j] == "\\":
                    j += 1
                j += 1
            if strings:
                blank(i, j + 1)
            i = j + 1
        elif c == "`":
            i = template(i + 1)
        else:
            i += 1
    return "".join(chars)


def flagged(text, rules):
    found = []
    masked = {}
    for rule in rules:
        if not re.search(rule["pattern"], text):
            continue
        strings = rule["scope"] == "code"
        if strings not in masked:
            masked[strings] = mask(text, strings)
        if re.search(rule["pattern"], masked[strings]):
            found.append(rule["id"])
    return sorted(found)


def is_test(path):
    return "/🧪️tests" in path or path.endswith(".test.ts")


if __name__ == "__main__":
    root, rules_file = sys.argv[1], sys.argv[2]
    rules = json.load(open(rules_file, encoding="utf8"))["rules"]
    result = {}
    for directory, names, files in os.walk(root):
        names[:] = [name for name in names if name != "node_modules"]
        for name in files:
            path = os.path.join(directory, name)
            relative = "/" + os.path.relpath(path, root).replace(os.sep, "/")
            if not name.endswith(".ts") or not is_test(relative):
                continue
            found = flagged(open(path, encoding="utf8").read(), rules)
            if found:
                result[relative[1:]] = found
    print(json.dumps(result, ensure_ascii=False, sort_keys=True))
