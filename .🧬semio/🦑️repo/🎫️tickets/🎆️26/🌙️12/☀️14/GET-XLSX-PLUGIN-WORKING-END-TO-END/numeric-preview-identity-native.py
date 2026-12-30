from pathlib import Path
import subprocess

base=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base')
source=(base/'✏️editor/🎮️commands/array-preview.rs').read_text()
start=source.index('/// 🪪 Names a paid numeric preview admission')
end=source.index('/// 📍 Fixed-size projection',start)
source=source[start:end]
out=Path(__file__).parent/'🗑️generated/numeric-preview-identity-native'
r=subprocess.run(['rustc','--crate-name','numeric_preview_id','--edition','2021','--test','-','-o',str(out)],input=source,text=True,capture_output=True)
if r.returncode:print(r.stderr);raise SystemExit(r.returncode)
r=subprocess.run([str(out)],text=True,capture_output=True);print(r.stdout);print(r.stderr);raise SystemExit(r.returncode)
