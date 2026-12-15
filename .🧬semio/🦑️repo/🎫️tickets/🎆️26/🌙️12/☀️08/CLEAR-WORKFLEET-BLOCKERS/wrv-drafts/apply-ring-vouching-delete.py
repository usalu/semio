#!/usr/bin/env python3
"""Draft (part 2, apply right after apply-ring-base-head.py and apply-register-flag.py are green, UNCOMPILED): deletes the vouching state that nothing reads any more. Rust: RingState.vouched, its load/clear/save column and the vouching of learn_heads (the ring learning stays). TS: PathRingV1.vouched, vouchHead and its call, the memo column. The ring memo becomes [path, head, ring] (version 1 readers ignore a missing column; a longer old row is read by its first three columns). Idempotent: python3 -I apply-ring-vouching-delete.py [--dry]."""
import re,sys
R="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/"
dry="--dry" in sys.argv
def edit(p,pairs):
    t=open(R+p,encoding="utf8").read();ch=False
    for old,new in pairs:
        if old not in t:
            assert new in t or new=="",(p,old[:90]);continue
        assert t.count(old)==1,(p,old[:90]);t=t.replace(old,new);ch=True
    if ch and not dry: open(R+p,"w",encoding="utf8").write(t)
    print(p,"changed" if ch else "already applied")
edit("⚙️engine/🦀️.rs",[
("pub touched: u64, pub vouched: BTreeSet<String> }","pub touched: u64 }"),
("                    let vouched: BTreeSet<String> = row[3].as_array().into_iter().flatten().filter_map(|item| item.as_str().map(str::to_owned)).collect();\n",""),
("touched: self.ring_tick, vouched });","touched: self.ring_tick });"),
("{ state.head = Some(head.to_owned()); state.vouched.clear(); changed = true; }","{ state.head = Some(head.to_owned()); changed = true; }"),
("json!([path, state.head, state.ring, state.vouched])","json!([path, state.head, state.ring])"),
("            let by = hlc_origin(&event.hlc).to_owned();\n            if let Some((hlc, head)) = head {\n                if hlc < event.hlc && (head == *sha256 || event.base.as_deref() == Some(head.as_str())) { self.ring_of(&event.path, &head).vouched.insert(by.clone()); }\n                if hlc < event.hlc && head != *sha256 { self.ring_of(&event.path, &head); } else { continue }\n            }\n            self.ring_of(&event.path, sha256).vouched.insert(by);\n",
 "            if let Some((hlc, head)) = head {\n                if hlc < event.hlc && head != *sha256 { self.ring_of(&event.path, &head); } else { continue }\n            }\n            self.ring_of(&event.path, sha256);\n"),
])
edit("🟦️.ts",[
("type PathRingV1={head:string|null;ring:string[];vouched:string[]};","type PathRingV1={head:string|null;ring:string[]};"),
("table.get(path)??{head:null,ring:[],vouched:[]};","table.get(path)??{head:null,ring:[]};"),
("{found.head=head;found.vouched=[];markRing(replica);}","{found.head=head;markRing(replica);}"),
("const rows:[string,string|null,string[],string[]][]=[];","const rows:[string,string|null,string[]][]=[];"),
("rows.push([path,state.head,state.ring,state.vouched]);","rows.push([path,state.head,state.ring]);"),
("for(const [path,head,ring,vouched] of value.paths)","for(const [path,head,ring] of value.paths)"),
(",vouched:Array.isArray(vouched)?vouched.filter(item=>typeof item===\"string\"):[]});","});"),
("for(const event of accepted)vouchHead(replica,event);\n",""),
])
t=open(R+"🟦️.ts",encoding="utf8").read()
a=t.find("/** 👁️ Notes that the origin of a put saw the head of its path")
if a>=0:
    b=t.index("\n}\n",a)+3
    if not dry: open(R+"🟦️.ts","w",encoding="utf8").write(t[:a]+t[b:].lstrip("\n"))
    print("vouchHead removed")
