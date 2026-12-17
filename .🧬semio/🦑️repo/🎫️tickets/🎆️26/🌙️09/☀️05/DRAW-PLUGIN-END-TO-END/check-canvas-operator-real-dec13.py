from pathlib import Path
ticket=Path(__file__).resolve().parent
original=ticket/'check-canvas-shell-admission-dec13.py'
script=original.read_text()
needle="shell+='\\n'+helper"
assert script.count(needle)==1
script=script.replace(needle,needle+"\nshell+='\\n'+(ticket/'canvas-operator-limits-dec13.rs').read_text()+'\\n'+(ticket/'check-canvas-operator-real-dec13.rs').read_text()",1)
assert script.count("'--nocapture','shell_admission'")==1
script=script.replace("'--nocapture','shell_admission'","'--nocapture','operator_real'",1)
exec(compile(script,str(original),'exec'),{'__file__':str(original)})
