#!/usr/bin/env python3
"""🔪️ Applies the bounded-turn receiving shape to the pack or ordinal receiver of one tree. Usage: python3 <this file> <tree root> pack|ordinal"""
import ast,pathlib,sys
root=pathlib.Path(sys.argv[1]);which={'pack':'📥️pack','ordinal':'🫴️ordinal'}[sys.argv[2]]
tree=ast.parse((pathlib.Path(__file__).parent/'🐍️restore-pack-ordinal.py').read_text())
pairs=next(ast.literal_eval(n.value) for n in tree.body if isinstance(n,ast.Assign) and n.targets[0].id=='PAIRS')
for path,changes in pairs.items():
    if which not in path:continue
    f=root/path;s=f.read_text()
    for previous,bounded in changes:
        if bounded in s:continue
        if s.count(previous)!=1:sys.exit(f"{path}: {s.count(previous)} matches of {previous[:90]!r}")
        s=s.replace(previous,bounded)
    if which=='🫴️ordinal' and 'owned::OwnedAdvanceSelection' not in s:s=s.replace('receiving::DslOwnedReceivingRecord','receiving::{owned::OwnedAdvanceSelection, DslOwnedReceivingRecord}')
    f.write_text(s)
