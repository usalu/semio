from pathlib import Path
import json,re,runpy,sys
root=Path.cwd()
base=root/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission"
source=(base/"🔁️reinstall/🦀️.rs").read_text()
if "--proposal" in sys.argv:source=runpy.run_path(str(Path(__file__).parent/"propose-reinstall-merge.py"))["merged"]
policy=json.loads((base/"🧬️schema/🔁️reinstall.json").read_text())
flux_path=base/"🔁️reinstall/✈️flight/../../../../🌐️remote-execution/🛰️sidecar/🚦️ready/🌬️source-in-flux/🧬️schema/🔣️.json"
flux=json.loads(flux_path.read_text())["definitions"]["Policy"]["const"]
keys=sorted(set(re.findall(r'(?<![\w:])number\("([^"]+)"\)',source)))
flux_keys=sorted(set(re.findall(r'flight::flux_number\("([^"]+)"\)',source)))
missing=[key for key in keys if type(policy.get(key)) is not int or policy[key]<0]
missing_flux=[key for key in flux_keys if type(flux.get(key)) is not int or flux[key]<0]
print(json.dumps({"keys":keys,"missing":missing,"fluxKeys":flux_keys,"missingFlux":missing_flux},ensure_ascii=False))
sys.exit(bool(missing or missing_flux))
