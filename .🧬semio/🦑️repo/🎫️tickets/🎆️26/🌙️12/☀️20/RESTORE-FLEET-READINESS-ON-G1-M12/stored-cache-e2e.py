from pathlib import Path
import hashlib,json,re
ticket=Path(__file__).parent
repo=Path.cwd()
sealed=repo/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed"
source=sealed/"🚦️trampoline/🟦️.ts"
policy=source.with_name("🧬️recovery.json")
generated=ticket/"🗑️generated"
candidate=generated/"recovery-candidate.json"
data=json.loads(policy.read_bytes())
assert ["cache","status"] not in data["commands"]
data["commands"].append(["cache","status"])
candidate.write_text(json.dumps(data,ensure_ascii=False))
original=source.read_text()
def replace(match):
    path=candidate if match[2]=="./🧬️recovery.json" else (source.parent/match[2]).resolve()
    assert path.is_file(),path
    return match[1]+str(path)+match[3]
scoped=re.sub(r'((?:from\s*|import\()["\x27])(\.\.?/[^"\x27]+)(["\x27])',replace,original)
assert str(candidate) in scoped
scoped=scoped.replace("import.meta.url",source.as_uri().__repr__())
(generated/"stored-trampoline.ts").write_text(scoped)
print(hashlib.sha256(source.read_bytes()).hexdigest(),hashlib.sha256(policy.read_bytes()).hexdigest())
