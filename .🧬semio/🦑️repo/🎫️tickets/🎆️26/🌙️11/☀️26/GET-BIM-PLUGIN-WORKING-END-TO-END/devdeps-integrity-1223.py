import pathlib,os,re
A=pathlib.Path(os.path.expanduser('~/.frz/features1223-r1/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'))
src=(A/'🎮️commands/🪜️move-storey/📦️packages/🦀️rust/Cargo.toml').read_text()
g=A/'🧵️gestures/📦️packages/🦀️rust/Cargo.toml';t=g.read_text()
for n in ['mut-any-146','mut-any-37','sheets']:
    line=re.findall(rf'^semio-s-artifact-bim-model-{n} = .*$',src,re.M)[-1]
    i=t.index('\n[dev-dependencies]\n')+len('\n[dev-dependencies]\n');t=t[:i]+line+'\n'+t[i:]
g.write_text(t)
fix=lambda m:f'path = "{os.path.relpath(os.path.normpath(A/"🎮️commands/🪜️move-storey/📦️packages/🦀️rust"/m.group(1)),g.parent)}"'
g.write_text(re.sub(r'(?m)^(semio-s-artifact-bim-model-(?:mut-any-146|mut-any-37|sheets) = \{ )path = "([^"]+)"',lambda m:m.group(1)+f'path = "{os.path.relpath(os.path.normpath(A/"🎮️commands/🪜️move-storey/📦️packages/🦀️rust"/m.group(2)),g.parent)}"',g.read_text()))
