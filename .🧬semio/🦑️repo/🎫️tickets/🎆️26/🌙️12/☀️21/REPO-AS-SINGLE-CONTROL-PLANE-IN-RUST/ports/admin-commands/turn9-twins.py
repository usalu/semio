"""Turn 9, run once from the repo root: the promise of `repo affected --dependents` (routed nowhere) becomes `repo fleet broken dependents`; the texts are embedded by Rust."""
import sys

M = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
L = M + "📚️library/🏗️build/"
edits = {}

def sub(path, old, new, count=1):
    text = edits.get(path) or open(path).read()
    if text.count(old) != count:
        sys.exit(f"{path}: expected {count} of {old!r}, found {text.count(old)}")
    edits[path] = text.replace(old, new)

texts = L + "🦀️rust-change/📖️texts/🔣️.json"
text = open(texts).read()
text = text.replace("(also: repo fleet broken dependents ...; repo fleet broken held)", "(also: repo fleet broken held)").replace("(auch: repo fleet broken dependents ...; repo fleet broken held)", "(auch: repo fleet broken held)")
edits[texts] = text.replace("repo affected --dependents", "repo fleet broken dependents")

change = L + "🦀️rust-change/⌨️command/🟦️.ts"
sub(change, "Runs `repo affected --dependents <crate|file> [--direct] [--limit N] [--json]` (also `repo fleet broken dependents ...`) and", "Runs `repo fleet broken dependents <crate|file> [--direct] [--limit N] [--json]` and")
sub(change, '&&rest[at-1]!=="--limit"&&rest[at-1]!=="--dependents");', '&&rest[at-1]!=="--limit");')
sub(change, 'words[0]==="held"?"held":rest.includes("--dependents")||words[0]==="dependents"?"dependents":undefined;', 'words[0]==="held"?"held":words[0]==="dependents"?"dependents":undefined;')
sub(change, 'const target=(rest.includes("--dependents")?rest[rest.indexOf("--dependents")+1]:words[1])??"";', 'const target=words[1]??"";')

changed = L + "🦀️rust-change/🧪️tests/🟦️.ts"
text = open(changed).read().replace('["--dependents",', '["dependents",').replace("Usage: repo affected --dependents", "Usage: repo fleet broken dependents")
edits[changed] = text

for path, text in edits.items():
    open(path, "w").write(text)
    print(path)
