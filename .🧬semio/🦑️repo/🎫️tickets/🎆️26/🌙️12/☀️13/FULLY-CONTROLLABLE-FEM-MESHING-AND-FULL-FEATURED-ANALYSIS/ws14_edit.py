import sys
def edit(path, pairs, count=1):
    s = open(path, encoding="utf8", newline="").read()
    crlf = "\r\n" in s
    for a, b in pairs:
        if crlf:
            a = a.replace("\r\n", "\n").replace("\n", "\r\n")
            b = b.replace("\r\n", "\n").replace("\n", "\r\n")
        n = s.count(a)
        if n < 1 or (count == 1 and n != 1):
            raise SystemExit(f"{path}: {n} matches for {a[:90]!r}")
        s = s.replace(a, b)
    open(path, "w", encoding="utf8", newline="").write(s)
