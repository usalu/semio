#!/usr/bin/env python3
# 🔂️ Lets a half-settled metadata admission be resumed (live tree, or ~/.rb/rm under build.lock). Usage: python3 <this file> <tree root> [<extra metadata.rs>...]
import sys,pathlib
base=pathlib.Path(sys.argv[1])/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest"
def edit(path,old,new):
    v=path.read_text()
    if new in v: return
    assert v.count(old)==1,(str(path)[-40:],old[:60],v.count(old))
    path.write_text(v.replace(old,new))
for path in [base/"metadata.rs",*map(pathlib.Path,sys.argv[2:])]:
    edit(path,'if slot.is_some(){return Err(refusal("original metadata destination is occupied"))}','if slot.is_some()&&admission.terminal_is_empty(){return Err(refusal("original metadata destination is occupied"))}')
edit(base/"🦀️.rs",'   if receiving.metadata.is_none(){let limits=','   if receiving.metadata.is_none()||!receiving.construction.terminal_is_empty(){let limits=')
receiver=base/"metadata.rs"
receiver.write_text(receiver.read_text().replace('cx.settle_receiving_scope()?;if scope.source_refusal','if scope.source_refusal'))
edit(base/"metadata-tests.rs",'"original metadata physical receipts {p:?}");result.unwrap()}','"original metadata physical receipts {p:?} {:?}",result.as_ref().err());result.unwrap()}')
edit(base/"metadata.json",'"turnFuel": [4096, 16384, 65536, 1048576]','"turnFuel": [8192, 16384, 65536, 1048576]')
