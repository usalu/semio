from pathlib import Path
import subprocess,sys
p,t=map(Path,sys.argv[1:])
g=t/"🗑️generated"
main=p/"📦️packages"/"🦀️rust"/"Cargo.toml"
inference=p/"🧬️schema"/"💡️inferences"/"📦️packages"/"🦀️rust"/"Cargo.toml"
mutations=p/"🧬️schema"/"🧬️mutations"/"📦️packages"/"🦀️rust"/"Cargo.toml"
entries=[
("base","test",main,["--test","mutation_laws","--test","owned_revision_laws","--test","canonical_save_laws","--test","mounted_store"]),
("cursors","test",inference,["--test","worksheet_cursor_laws"]),
("retained","test",mutations,["--test","retained_replacement_native"]),
("windows","check",mutations,["--target","x86_64-pc-windows-gnu"]),
("linux","check",mutations,["--target","x86_64-unknown-linux-gnu"]),
]
failure=False
for name,op,manifest,args in entries:
    path=g/f"structural-revision-{name}.log"
    with path.open("w") as log:
        proc=subprocess.run(["repo","cargo","--store=shared","--configuration=prototype","--",op,"--locked","--manifest-path",str(manifest),*args],stdout=log,stderr=subprocess.STDOUT)
    print(f"{name} {proc.returncode}",flush=True)
    failure |= proc.returncode != 0
sys.exit(failure)
