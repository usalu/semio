"""🃏 Compare complete ordered ignore verdicts and evaluation time across compiled Rust probes."""
from pathlib import Path
import hashlib,json,statistics,subprocess
t=Path(__file__).parent
g=t/"🗑️generated"
r=g/"routes"
rules=r/"pattern-index-rules.txt"
paths=r/"pattern-index-corpus.txt"
reference=(r/"pattern-index-reference.bin").read_bytes()
samples={"literal-before":[],"literal":[]}
for n in range(7):
    for role in (["literal-before","literal"] if n%2==0 else ["literal","literal-before"]):
        result=subprocess.run([g/("pattern-index-"+role),rules,paths],capture_output=True,check=True)
        assert result.stdout==reference
        samples[role].append(int(result.stderr)/1000)
sha=lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
report={"paths":len(reference),"ignored":sum(reference),"samplesMs":samples,"medianMs":{k:statistics.median(v) for k,v in samples.items()},"inputs":{p.name:sha(p) for p in (rules,paths,g/"pattern-index-literal-before",g/"pattern-index-literal")}}
(r/"pattern-index-literal.json").write_text(json.dumps(report,indent=2))
print(report["medianMs"],flush=True)
