from pathlib import Path
import ast
import json
import os
import subprocess
from wfc_runner_command import wfc_runner_command

root=Path(__file__).resolve().parent
generated=next(path for path in root.iterdir() if path.name.endswith("generated"))
runner=root/"wfc-work-grant-build.ps1"
controller=root/"wfc-after-select-fem-controller.py"
ast.parse(controller.read_text(encoding="utf-8"))
environment=os.environ.copy()
environment["WFC_TEST_LAUNCHER"]=str(runner)
parse="$tokens=$null; $errors=$null; [void][System.Management.Automation.Language.Parser]::ParseFile($env:WFC_TEST_LAUNCHER,[ref]$tokens,[ref]$errors); if ($errors.Count) { $errors | Out-String | Write-Error; exit 1 }"
command=wfc_runner_command(runner,"wfc-proof.log")
subprocess.run([command[0],"-NoProfile","-Command",parse],env=environment,check=True)
stub=generated/"wfc-runner-utf8-probe.ps1"
stub.write_text('param([switch]$Resume,[string]$Package,[string]$LogLeaf)\n@{resume=$Resume.IsPresent;package=$Package;log=$LogLeaf;marker="🧬"} | ConvertTo-Json -Compress\n',encoding="utf-8")
result=subprocess.check_output(wfc_runner_command(stub,"wfc-proof.log"),encoding="utf-8-sig")
assert json.loads(result)=={"resume":True,"package":"semio-hub-wfc-component","log":"wfc-proof.log","marker":"🧬"}
assert "wfc_runner_command(runner, build_log)" in controller.read_text(encoding="utf-8")
print("UTF-8 launcher parses and PowerShell 7 dispatch preserves parameters; no Cargo was invoked.")
