"""🧪 Exercise the actual bound orientation helper against a neutral fixture."""
import json, subprocess
from pathlib import Path
ticket=Path(__file__).parent
source=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/🧱️base/🚪️io/📐️geometry/🏗️solid-builder/🦀️.rs").read_text()
start=source.index("fn orient_bound<")
end=source.index("\n}\n",start)+2
helper=source[start:end]
assert "orient_bound(&mut members, &bound_attrs);" in source
fixture=json.loads((ticket/"🔣️step-bound-orientation.json").read_text())
out=ticket/"🗑️generated";out.mkdir(exist_ok=True)
checks=[]
for case in fixture["cases"]:
 inp=repr([(i,b) for i,b in fixture["input"]]).replace("True","true").replace("False","false")
 expect=repr([(i,b) for i,b in case["expected"]]).replace("True","true").replace("False","false")
 marker=".T." if case["orientation"] else ".F."
 checks.append(f'let mut v=vec!{inp}; orient_bound(&mut v, "\'\', #14, {marker})"); assert_eq!(v,vec!{expect});')
code=helper+"\nfn main(){"+"".join(checks)+"}\n"
entry=out/"step-bound-check.rs";entry.write_text(code)
subprocess.run(["repo","tools","exec","--light","rustc","--",str(entry),"-o",str(out/"step-bound-check")],check=True)
subprocess.run(["repo","tools","exec","--light","python","--","-B","-c","import subprocess,sys; subprocess.run([sys.argv[1]],check=True)",str(out/"step-bound-check")],check=True)
print("PASS real bound helper and neutral orientations")
