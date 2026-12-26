"""🏷️ For each step script: the functions and types it names that gateway-src (which has set 2) declares and live-next does not."""
import pathlib, re, subprocess

ROOT = pathlib.Path("/Users/ueli/Documents/semio")
T = pathlib.Path(__file__).resolve().parents[1]
DECLARATION = re.compile(r"\b(?:fn|struct|enum|trait|const|static|type|mod)\s+([A-Za-z_][A-Za-z0-9_]{5,})")

def declared(tree):
    run = subprocess.run(["grep", "-rhoE", r"\b(fn|struct|enum|trait|const|static|type|mod)[[:space:]]+[A-Za-z_][A-Za-z0-9_]{5,}", "--include=*.rs", "--exclude-dir=target", str(ROOT / ".cache/native-mcp" / tree / "🧰️framework")], capture_output=True, text=True)
    return {line.split()[-1] for line in run.stdout.splitlines()}

live, gateway = declared("live-next"), declared("gateway-src")
for line in (T / "set2-audit/steps.txt").read_text().splitlines():
    name, script = line.split("|")[:2]
    path = T / script
    if not path.exists():
        continue
    text = path.read_text()
    for extra in path.parent.glob("*.rs") if path.parent != T else []:
        text += extra.read_text()
    named = set(DECLARATION.findall(text))
    lost = sorted(n for n in named if n in gateway and n not in live)
    have = sum(1 for n in named if n in live)
    print(f"{name}|named={len(named)}|in-live-next={have}|lost={len(lost)}|{','.join(lost[:8])}")
