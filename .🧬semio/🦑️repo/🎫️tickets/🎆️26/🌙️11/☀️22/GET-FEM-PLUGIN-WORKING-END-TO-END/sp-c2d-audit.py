import re, subprocess, sys, io
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf8")
root = "C:/semio"
files = subprocess.run(["git", "-C", root, "diff", "--name-only", "-z"], capture_output=True).stdout.decode("utf8").split("\0")
fix = len(sys.argv) > 1 and sys.argv[1] == "fix"
for f in files:
    if not f.endswith(".rs"):
        continue
    p = root + "/" + f
    if "canvas2d-scene" in f or "geometry" in f:
        continue
    try:
        s = open(p, encoding="utf8", newline="").read()
    except OSError:
        continue
    out, i, bad = [], 0, 0
    for m in re.finditer(r",?\s*overlay_layers_json: None", s):
        k = m.start()
        depth, j = 0, k - 1
        while j >= 0:
            c = s[j]
            if c == "}":
                depth += 1
            elif c == "{":
                if depth == 0:
                    break
                depth -= 1
            j -= 1
        head = s[max(0, j - 40):j].rstrip()
        seg = s[max(0, j - 300):j]
        fn_at = seg.rfind("fn ")
        is_fn = fn_at >= 0 and "->" in seg[fn_at:] and ";" not in seg[fn_at:] and "=" not in seg[fn_at:].replace("->", "").replace("=>", "")
        if is_fn or "Canvas2dScene" not in head[-40:] and not head.endswith("Self"):
            bad += 1
            print("BAD", f[-60:], s[:k].count("\n") + 1, repr(head[-30:]))
            if fix:
                out.append(s[i:m.start()])
                i = m.end()
        elif head.endswith(")") or head.endswith("->"):
            pass
    if fix and bad:
        out.append(s[i:])
        open(p, "w", encoding="utf8", newline="").write("".join(out))
print("done")
