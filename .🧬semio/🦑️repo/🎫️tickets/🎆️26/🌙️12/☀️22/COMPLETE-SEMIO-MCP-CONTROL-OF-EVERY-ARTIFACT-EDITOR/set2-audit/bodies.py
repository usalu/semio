"""⚖️ Compares the bodies of the functions a step script names between final-src and live-next: bodies.py <script> [file …]."""
import pathlib, re, subprocess, sys

C = pathlib.Path("/Users/ueli/Documents/semio/.cache/native-mcp")
T = pathlib.Path(__file__).resolve().parents[1]
FUNCTION = re.compile(r"\bfn\s+([A-Za-z_][A-Za-z0-9_]*)")

def body(text, at):
    start = text.find("{", at)
    semicolon = text.find(";", at)
    if start < 0 or 0 <= semicolon < start:
        return text[at:semicolon]
    depth, i = 0, start
    while i < len(text):
        c = text[i]
        if c == '"':
            i += 1
            while i < len(text) and text[i] != '"':
                i += 2 if text[i] == "\\" else 1
        elif c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                break
        i += 1
    return text[at:i + 1]

def squeeze(source):
    return re.sub(r"\s+", "", re.sub(r"//[^\n]*", "", source))

for script in sys.argv[1:]:
    text = (T / script).read_text()
    paths = set()
    for literal in re.findall(r"'([^'\n]*\.rs)'|\"([^\"\n]*\.rs)\"", text):
        tail = (literal[0] or literal[1]).split("/")
        paths.add("/".join(tail[-3:]))
    named = set(FUNCTION.findall(text))
    hits = []
    run = subprocess.run(["grep", "-rlE", r"fn (" + "|".join(sorted(named) or ["xxxxxxxx"]) + r")\b", "--include=*.rs", "--exclude-dir=target", "--exclude-dir=🧪️tests", str(C / "final-src/🧰️framework")], capture_output=True, text=True)
    for file in run.stdout.splitlines():
        relative = file.split("final-src/")[1]
        other = C / "live-next" / relative
        old = pathlib.Path(file).read_text()
        new = other.read_text() if other.exists() else ""
        if old == new:
            continue
        for name in named:
            a = [squeeze(body(old, m.start())) for m in re.finditer(r"\bfn\s+%s\b" % name, old)]
            b = [squeeze(body(new, m.start())) for m in re.finditer(r"\bfn\s+%s\b" % name, new)]
            if a and sorted(a) != sorted(b):
                hits.append((relative.split("🔨️modules/")[-1], name, len(a), len(b)))
    print(f"== {script}: {len(named)} functions named; {len(hits)} differ")
    for file, name, a, b in sorted(hits):
        print(f"  {name} ({'absent in live-next' if not b else 'differs'}) {file[:120]}")
