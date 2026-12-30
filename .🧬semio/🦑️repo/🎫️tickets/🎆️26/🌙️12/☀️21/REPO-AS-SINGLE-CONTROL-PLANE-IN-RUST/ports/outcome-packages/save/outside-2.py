"""🧷️ Keeps the state before the merge of the files outside the repo modules: python3 -I outside-2.py <scratch folder>"""
import pathlib, shutil, sys
S = pathlib.Path(sys.argv[1]); old = S / "outside-base"; new = S / "outside-base-2"
shutil.rmtree(new, ignore_errors=True)
for path in [p.relative_to(old) for p in old.rglob("*") if p.is_file()]:
    (new / path).parent.mkdir(parents=True, exist_ok=True); shutil.copy2(S / "tree" / path, new / path); print("kept", path.name)
