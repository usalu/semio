"""Run the actual Rust matcher against the shared cases using previously compiled dependencies."""
from pathlib import Path
import json
import os
import subprocess

root=Path.cwd()
ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
source=root/"🧰️framework/🔨️modules/🧬️schema/✅️validator"
cases=json.loads((source/"🧪️tests/🏎️patterns/🧫️fixtures/repetition.json").read_text())
deps=generated/"optimized/release/deps"
value=max(deps.glob("libsemio_framework_value-*.rlib"),key=lambda path:path.stat().st_mtime_ns)
rustc=Path(os.environ["SEMIO_LEAF_RUSTC"])
out=generated/"matcher-leaf"
out.mkdir(exist_ok=True)
code=out/"check.rs"
quote=lambda value:json.dumps(value,ensure_ascii=False)
lines=[f'#[path={quote(str(source/"🔤️pattern/🦀️.rs"))}] mod pattern;', 'fn main() {']
for case in cases:
    expression=quote(case["pattern"])
    lines.extend(["{", f"let matcher=pattern::PatternMatcher::compile({expression}).unwrap();",
       f'let input={quote(case["atom"])}.repeat({case["count"]})+{quote(case["suffix"])};',
       f'assert_eq!(matcher.is_match(&input),{str(case["expected"]).lower()});',
       'assert_eq!(matcher.is_match_with_cancellation(&input, &|| false), Some(matcher.is_match(&input)));'])
    if "cancelAfterPolls" in case:
        limit=case["cancelAfterPolls"]
        lines.extend(["let polls=std::cell::Cell::new(0);",
           f"assert_eq!(matcher.is_match_with_cancellation(&input, &|| {{polls.set(polls.get()+1);polls.get()>={limit}}}),None);",
           f"assert_eq!(polls.get(),{limit});"])
    lines.append("}")
lines.append("}")
code.write_text("\n".join(lines))
binary=out/("check.exe" if os.name=="nt" else "check")
subprocess.run([rustc,"--edition=2024","-C","debuginfo=0","-L","dependency="+str(deps),"--extern","semio_framework_value="+str(value),code,"-o",binary],check=True)
subprocess.run([binary],check=True,timeout=60)
print(len(cases),"Rust matcher cases passed")
