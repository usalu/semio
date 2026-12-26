# 🔗️ Replacing one framework crate in a finished BIM component

After energy's `link/README.md` (ticket `ENERGY-PLUGIN-END-TO-END`). **Never run for BIM**: the scripts below that are ours have unit tests, the whole route has not been walked.

## Limit
Only changes inside bodies of functions that are **not generic** and not inlined into other crates. No changed signature, type, trait, constant or dependency, no new public item that another crate needs: then the crates above keep code of the old crate and a full lane is needed. Schema, mutation or descriptor changes always need a full lane.

## What a good link keeps
`component-collect.py` writes `~/.frz/bim-lane-NAME.tar.gz`: `lane/<id>/**` (`.rlib`, `.rmeta`, `.dylib`, external crates included), `run/` (unit graph, cargo log), `calls/<key>/` (`call.json` with arguments, environment and loose objects of each `rustc` and linker call of the component crate, recorded by `record-calls.py`) and `facts.json`. The sealed source in `facts.json` must stay (`~/.l/3f08/c/<id>`), and the toolchain `nightly-2026-07-20`.
Check the last line of the collect step: `MISSING: recorded calls` means step 4 is not possible without recording a link again.

## Steps
1. Unpack and copy the source with the fix:
```bash
mkdir -p ~/.frz/bim-relink && tar -xzf ~/.frz/bim-lane-NAME.tar.gz -C ~/.frz/bim-relink
```
```bash
cp -Rc "$(python3 -I -c 'import json,os;print(json.load(open(os.path.expanduser("~/.frz/bim-relink/facts.json")))["snapshot"])')" ~/.frz/bim-relink/tree
```
2. Edit the crate's files in `~/.frz/bim-relink/tree`.
3. Recompile it under its own identity. Copy energy's `crates.py` and `replace.py` into `~/.frz/bim-relink/` and set in the copies: `W=~/.frz/bim-relink`, `OLD=` the snapshot of `facts.json`, `N=~/.frz/bim-relink/tree`, `LANE=~/.frz/bim-relink/lane/<id>`, the unit graph `run/unit-graph-prototype-00.json`. Compare the flags of `call(i)` with a recorded `rustc` call and drop `-C linker-plugin-lto` (BIM's archives hold wasm objects, not bitcode). Then `python3 -I replace.py <crate_name>`; its last line must show no `gone` symbols.
4. Link with the replaced archive (`--check` first):
```bash
python3 -I relink.py ~/.frz/bim-relink ~/.frz/bim-relink/semio_hub_bim_component.wasm --check <crate_name>=$HOME/.frz/bim-relink/replaced/lib<crate_name>.rlib
```
The same without `--check` links. Repeat steps 3 and 4 per crate (several `name=path` pairs are allowed).
5. Describe, verify and hash the linked component as energy's `site/finish-component.ts` does, with the unchanged descriptor root of the good build, then the site chain (`site/component.sh`). Not tried for BIM.

Time and memory: energy measured under 2 min per crate and about 6 min and 3 GB for its ThinLTO link. BIM links without LTO; not measured.
