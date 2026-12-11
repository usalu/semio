"""🧯️ Builds the warden `script` kind pattern and the interpreter identities, and checks them against the runtime cases with Python `re`.

Prints the JSON-escaped strings to paste into the warden schema (`Kinds`, `Identities`).
"""
import json, re, sys

INTERP = r"(?:bun|node|deno|python(?:3(?:\.\d+)?)?)(?:\.exe)?"
EXE = rf"""(?:"(?:[^"]*[\\/])?{INTERP}"|'(?:[^']*[\\/])?{INTERP}'|(?:[^\s"']*[\\/])?{INTERP})"""
VAL = r"""(?:"[^"]*"|'[^']*'|[^\s"']+)"""
VALUED = r"(?:conditions|require|import|loader|preload|config|cwd|env-file|max-old-space-size)"
OPT = rf"""(?:(?:--{VALUED}|-[rXW])\s+{VAL}|--(?!(?:(?:eval|print)(?:=|\s|$)|{VALUED}(?:\s|$)))[\w-]+(?:={VAL})?|-(?![ercmXW](?:\s|$))[A-Za-z][\w-]*(?:={VAL})?)\s+"""
EXT = r"\.(?:[cm]?[jt]sx?|py)"
LAUNCHER = r"""(?!(?:"[^"]*[\\/]|'[^']*[\\/]|[^\s"']*[\\/])?script\.ts["']?(?:\s|$))"""
INFRA = r"""(?!(?:"[^"]*|'[^']*|[^\s"']*)(?:🛍️products[\\/]🦑️repo[\\/]🔨️modules|🏃️process[\\/]🪓️termination)[\\/])"""
FILE = rf"""(?:"[^"]*{EXT}"|'[^']*{EXT}'|[^\s"']+{EXT})"""
PATTERN = rf"""^{EXE}\s+(?:{OPT})*(?:--\s+)?(?:run\s+)?(?:-m\s+[A-Za-z_][\w.]*|{LAUNCHER}{INFRA}{FILE})(?:\s|$)"""
IDENTITIES = [
    r"""^(?:\S*[\\/])?(?:bun|node|deno|python(?:3(?:\.\d+)?)?)(?:\.exe)?\s(?:.*\s)?["']?<workspace>[\\/]""",
    r"^<workspace>[\\/]\S*[\\/]python(?:3(?:\.\d+)?)?(?:\.exe)?\s",
]

CASES = {
    "/w/.cache/b/t/m/bun/h0/bun /w/script.ts repo capacity run -- x": False,
    '"C:\\W S\\bun.exe" "C:\\W S\\script.ts" -- "C:\\W S\\node_modules\\vite\\bin\\vite.js"': False,
    "/w/.cache/b/t/m/bun/h0/bun --import /w/node_modules/vite/bin/vite.js /w/script.ts": False,
    "/w/.cache/b/t/m/bun/h0/bun --max-old-space-size /w/node_modules/vite/bin/vite.js /w/script.ts": False,
    "/a/semio/runtimes/bun/h/bun r3-validate.ts --file /w/x.json --volumes": True,
    "/a/semio/runtimes/bun/h/bun /w/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts --file /w/a.json": True,
    "/a/semio/runtimes/bun/h/bun run draw-house.ts 100 grid all": True,
    "/a/semio/runtimes/bun/h/bun --smol render.mjs": True,
    "/a/semio/runtimes/bun/h/bun /w/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/📜️script.ts repo cache gc": False,
    "/a/semio/runtimes/bun/h/bun /w/🧰️framework/🔨️modules/🏃️process/🪓️termination/🧹️reaper/📜️script.ts 58049": False,
    "/usr/bin/python3 -u author-house.py": True,
    "/w/.env/bin/python3.14 -m pytest -q": True,
    "python3 -c print(1)": False,
    "/usr/bin/python3 -X dev /w/a.py": True,
    "node -e 1": False,
    "bunx vite": False,
    "zsh -c bun x.ts": False,
}

pattern = re.compile(PATTERN)
wrong = [command for command, expected in CASES.items() if bool(pattern.search(command)) != expected]
if wrong:
    sys.exit("mismatch: " + json.dumps(wrong, ensure_ascii=False))
print(json.dumps({"pattern": PATTERN, "identities": IDENTITIES}, ensure_ascii=False, indent=1))
