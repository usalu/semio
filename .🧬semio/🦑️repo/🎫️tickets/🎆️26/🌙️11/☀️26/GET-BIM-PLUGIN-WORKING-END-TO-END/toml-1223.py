import tomllib,pathlib,sys,os
n=0
for p in pathlib.Path(os.path.expanduser('~/.frz/features1223-r1')).rglob('Cargo.toml'):
    n+=1
    try: tomllib.loads(p.read_text())
    except Exception as e: print(p,e)
print("parsed",n)
