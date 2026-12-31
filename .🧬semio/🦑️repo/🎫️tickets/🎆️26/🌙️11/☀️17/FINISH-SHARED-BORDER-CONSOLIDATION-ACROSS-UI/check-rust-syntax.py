from pathlib import Path
import json,subprocess,sys
ticket=Path(__file__).parent
files=set(sys.argv[1:])
if not files:
    for name in ['fixture-syntax.cjs','editor-conventions.cjs']:
        source=(ticket/name).read_text().split('const files=',1)[1]
        files.update(json.JSONDecoder().raw_decode(source)[0])
rustc=subprocess.check_output(['rustup','which','rustc'],text=True).strip()
for path in sorted(files):
    subprocess.run([rustc,'--crate-name','fixture','--edition=2024','-Zparse-crate-root-only',path],check=True)
print('Parsed',len(files),'Rust sources with the workspace toolchain')
