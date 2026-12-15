#!/usr/bin/env python3
"""Draft (closure + TS, wave B only): the ring hold applies only to a put whose base is NOT the current head. A put whose base is the head was written by a replica that had applied that head (causal proof), so it is never a stale tree; the stale tree of FV 6.17 (m14, m13: register row adopted the head hash without the content) is vouched for explicitly on the publisher side (apply-publisher-vouch.py: an unverified register row publishes no base, so the existing rule 'no base + older content = held' catches it). RingCase loses `sawHead` and `reassert`; ring_holds/ringVerdictV1 lose the two arguments; the 4 rows that depended on them change.
Run: python3 -I apply-ring-base-head.py [--dry]. Idempotent. Part 2 (not here): delete the now unwritten evidence state (Rust RingState.vouched + learn_heads vouching + 4th memo column, TS rings vouched + sawHeadV1's callers) once this is green."""
import json,sys
S="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/"
dry="--dry" in sys.argv
def rd(p): return open(S+p,encoding="utf8").read()
def wr(p,t):
    if not dry: open(S+p,"w",encoding="utf8").write(t)
def edit(p,pairs):
    t=rd(p);ch=False
    for old,new in pairs:
        if new in t:
            continue
        assert old in t,(p,old[:80])
        assert t.count(old)==1,(p,old[:80]);t=t.replace(old,new);ch=True
    if ch: wr(p,t)
    print(p,"changed" if ch else "already applied")
def verdict(row):
    ring=row["ring"];head=row["head"];lim=ring.index(head) if head in ring else len(ring)
    old=lambda c:c in ring and ring.index(c)<lim
    return "hold" if row["sha256"]!=head and old(row["sha256"]) and (row["base"] is None or (row["base"]!=head and old(row["base"]))) else "apply"
edit("🎣️tiers/🦀️.rs",[
("pub fn ring_holds(ring: &[String], head: &str, sha256: &str, base: Option<&str>, saw_head: bool, reassert: bool) -> bool {","pub fn ring_holds(ring: &[String], head: &str, sha256: &str, base: Option<&str>) -> bool {"),
("base.is_none_or(|base| if base == head { !(saw_head || reassert) } else { older(base) })","base.is_none_or(|base| base != head && older(base))"),
])
edit("🎣️tiers/🟦️.ts",[
("export function ringVerdictV1(ring:readonly string[],head:string,sha256:string,base:string|null,sawHead:boolean,reassert:boolean):\"apply\"|\"hold\"{","export function ringVerdictV1(ring:readonly string[],head:string,sha256:string,base:string|null):\"apply\"|\"hold\"{"),
("&&(base===null||(base===head?!(sawHead||reassert):older(base)))?\"hold\":\"apply\";","&&(base===null||(base!==head&&older(base)))?\"hold\":\"apply\";"),
])
t=rd("🎣️tiers/🟦️.ts")
a=t.index("/** 🗃️ The verdict on one incoming put against the ring of its path");b=t.index("\n",a)
new="/** 🗃️ The verdict on one incoming put against the ring of its path: `hold` when its content is an older content of the path (in the ring), it is not on the head, and its base is absent or an older content too; `apply` otherwise. A base that IS the head is causal proof that the writer had applied the head, so such a put is an edit of its own and never held, whatever its content: the stale tree that adopted a head hash without the content is stopped by its publisher, which writes no base for a register row it never verified. Pure; the Rust twin and the Python oracle play the same vectors."
if new not in t:
    wr("🎣️tiers/🟦️.ts",t[:a]+new+t[b:])
    print("🎣️tiers/🟦️.ts docstring changed")
sch=json.loads(rd("🎣️tiers/🧬️schema/🔣️.json"));d=sch["definitions"]["RingCase"]
if "sawHead" in d["properties"]:
    d["required"]=[k for k in d["required"] if k not in("sawHead","reassert")]
    d["properties"].pop("sawHead");d["properties"].pop("reassert")
    d["description"]="EN: the verdict on one incoming put against the ring of its path: `ring` the replaced contents oldest first, `head` the content the replica holds, `sha256` the content of the put and `base` the content it was written on (null without). hold: the content is an older content of the ring, differs from the head, and the base is absent or an older content of the ring too; apply: anything else, in particular every put whose base is the head (its writer had applied the head). DE: Das Urteil über einen eingehenden Put gegen den Ring seines Pfads: hold: der Inhalt ist ein älterer Inhalt des Rings, weicht vom Stand ab und die Basis fehlt oder ist ebenfalls ein älterer Inhalt des Rings; apply: alles andere, insbesondere jeder Put, dessen Basis der Stand ist (sein Schreiber hatte den Stand angewendet)."
    wr("🎣️tiers/🧬️schema/🔣️.json",json.dumps(sch,indent=2,ensure_ascii=False)+"\n");print("schema changed")
else: print("schema already applied")
P="🎣️tiers/🧪️tests/🧫️fixtures/🔣️.json"
lines=rd(P).split("\n")
L=next(i for i,l in enumerate(lines) if l==' "ringVerdicts": [');E=next(i for i in range(L+1,len(lines)) if lines[i] in(' ],',' ]'))
rows=json.loads("{"+"\n".join(lines[L:E+1]).rstrip(",")+"}")["ringVerdicts"]
if any("sawHead" in r for r in rows):
    names={"g1-m14 re-puts a content g1-m08 pushed and g1-m03 replaced, on g1-m03's head, without ever having seen that head: held":"a put of an older content on the head applies: its base is the head, so its writer applied the head (the stale tree that never did publishes no base)",
    "the same revert by an origin that authored or built on the head is a deliberate revert: applied":"the same revert by an origin that authored or built on the head applies",
    "a put on the head with new content is applied although the origin never saw the head (an edit of its own)":"a put on the head with new content applies (an edit of its own)",
    "adversarial: a stale origin blindly re-puts the older content X on the head H that the receiver authored itself is held (the authorship of the receiver is no evidence for the writer)":"a put of an older content on a head the receiver authored itself applies when its base is that head",
    "the republish of a holder of a stale put (explicit marker, base = the held put = the head) applies":"the republish of a holder of a stale put (base = the held put = the head) applies",
    "the marker does not lift the hold of a put on an older base":"a put of an older content on an older base is held",
    "the marker does not lift the hold of a put without a base":"a put without a base whose content is an older content of the path is held"}
    out=[]
    for r in rows:
        r={k:v for k,v in r.items() if k not in("sawHead","reassert")}
        before=r["verdict"];r["name"]=names.get(r["name"],r["name"]);r["verdict"]=verdict(r);out.append(r)
        if before!=r["verdict"]: print("  flipped:",before,"->",r["verdict"],r["name"][:90])
    seen={}
    for r in out:
        assert r["name"] not in seen,("duplicate name",r["name"]);seen[r["name"]]=1
    block=json.dumps({"ringVerdicts":out},indent=1,ensure_ascii=False).split("\n")[1:-1]
    block[-1]=block[-1]+("," if lines[E].endswith(",") else "")
    lines[L:E+1]=block;wr(P,"\n".join(lines));print(P,"changed: rows",len(out),"verdicts",[r["verdict"] for r in out])
else: print(P,"already applied")
edit("🎣️tiers/🧪️tests/🦀️.rs",[('row["base"].as_str(), row["sawHead"].as_bool().unwrap(), row["reassert"].as_bool().unwrap());','row["base"].as_str());')])
edit("🎣️tiers/🧪️tests/🟦️.ts",[("ringVerdictV1(row.ring,row.head,row.sha256,row.base,row.sawHead,row.reassert)","ringVerdictV1(row.ring,row.head,row.sha256,row.base)")])
edit("🎣️tiers/🧪️tests/🐍️.py",[('(case["base"] is None or ((not (case["sawHead"] or case["reassert"])) if case["base"]==case["head"] else old(case["base"])))','(case["base"] is None or (case["base"]!=case["head"] and old(case["base"])))')])
edit("🎣️tiers/🧪️tests/🗃️recovered.test.ts",[("CASE WHEN ?3=?2 THEN NOT (?5 OR ?6) ELSE EXISTS(","CASE WHEN ?3=?2 THEN 0 ELSE EXISTS("),(",JSON.stringify(r.ring),r.sawHead?1:0,r.reassert?1:0)",",JSON.stringify(r.ring))"),("ringVerdictV1(r.ring,r.head,r.sha256,r.base,r.sawHead,r.reassert)","ringVerdictV1(r.ring,r.head,r.sha256,r.base)")])
R="🔁️replica/"
edit(R+"⚙️engine/🦀️.rs",[
("let (head, head_author) = match self.manifest.get(&event.path) { Some(Entry { hlc, operation: Operation::Put { sha256: head, .. } }) if *hlc < event.hlc => (head.clone(), hlc_origin(hlc).to_owned()), _ => { kept.push(event); continue } };","let head = match self.manifest.get(&event.path) { Some(Entry { hlc, operation: Operation::Put { sha256: head, .. } }) if *hlc < event.hlc => head.clone(), _ => { kept.push(event); continue } };"),
("            let saw = state.vouched.contains(hlc_origin(&event.hlc)) || head_author == hlc_origin(&event.hlc);\n",""),
("if !ring_holds(&state.ring, &head, sha256, event.base.as_deref(), saw, matches!(event.kind, Some(Kind::Reassert))) {","if !ring_holds(&state.ring, &head, sha256, event.base.as_deref()) {"),
("ring_holds(&self.ring_of(path, &head).ring.clone(), &head, &sha256, None, true, false)","ring_holds(&self.ring_of(path, &head).ring.clone(), &head, &sha256, None)"),
])
edit(R+"🟦️.ts",[
("ringVerdictV1(seen,shortSha(head)!,shortSha(event.sha256)!,shortSha(event.base),sawHeadV1(replica,id,origin,event.hlc,head),event.reassert===true)","ringVerdictV1(seen,shortSha(head)!,shortSha(event.sha256)!,shortSha(event.base))"),
])
t=rd(R+"🟦️.ts")
a=t.find("/** 👁️ Whether `origin` saw the head of the path");
if a>=0:
    b=t.index("\n}\n",a)+3
    wr(R+"🟦️.ts",t[:a]+t[b:].lstrip("\n"));print("sawHeadV1 removed")

T=R+"🧪️tests/🧓️stale-ring.ts"
t=rd(T)
if "the evidence that an origin saw the head survives a restart" in t:
    a=t.index('test("a blind re-put of a replaced content on a head its origin never held is held');b=t.index('test("the explicit republish marker lifts the hold')
    mid='''test("a put of an older content on the head applies, whoever wrote it: its base is the head, so its writer applied the head",async()=>{
 const {tree,put,open}=await world();
 const b=await open();
 try{
  await put("g1-m08","one\\n",-9000,null);await followOnceV1(b);
  await put("g1-m03","two\\n",-8000,sha("one\\n"));await followOnceV1(b);
  await put("g1-m14","one\\n",-7000,sha("two\\n"));await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("one\\n");
  await put("g1-m03","two\\n",-6000,sha("one\\n"));await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("two\\n");
  await put("g1-m03","one\\n",-5000,sha("two\\n"));await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("one\\n");
 }finally{await closeReplicaV1(b);}
},120_000);

'''
    t=t[:a]+mid+t[b:]
    a=t.index('test("the explicit republish marker lifts the hold')
    tail='''test("a put without a base or on an older base stays held, the explicit republish marker lifts neither",async()=>{
 const {tree,put,open}=await world();
 const b=await open();
 try{
  await put("g1-m08","one\\n",-9000,null);await followOnceV1(b);
  await put("g1-m03","two\\n",-8000,sha("one\\n"));await followOnceV1(b);
  await put("g1-m05","three\\n",-7500,sha("two\\n"));await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("three\\n");
  await put("g1-m14","one\\n",-7000,null,true);await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("three\\n");
  await put("g1-m14","one\\n",-6000,sha("one\\n"),true);await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("three\\n");
  await put("g1-m14","one\\n",-5000,sha("three\\n"));await followOnceV1(b);
  expect(readFileSync(join(tree,path),"utf8")).toBe("one\\n");
 }finally{await closeReplicaV1(b);}
},120_000);
'''
    c=t.index("\n",t.index("},120_000);",a))+1
    t=t[:a]+tail+t[c:]
    wr(T,t);print(T,"changed")
else: print(T,"already applied")

E_T=R+"⚙️engine/🧪️tests/🦀️.rs"
et=rd(E_T)
marker="fn a_deliberate_revert_to_an_older_content_sticks_on_every_peer_at_once()"
if marker not in et:
    wr(E_T,et.rstrip("\n")+'''

#[test]
fn a_deliberate_revert_to_an_older_content_sticks_on_every_peer_at_once() {
    let store = temp("rvstore");
    let (sa, sb, sc) = (settings_of("a", &store), settings_of("b", &store), settings_of("c", &store));
    put(&sa.worktree, "notes.txt", "one", 1_700_000_000);
    let mut a = Replica::open(sa.clone()).unwrap();
    a.publish_all().unwrap();
    let mut b = Replica::open(sb.clone()).unwrap();
    let mut c = Replica::open(sc.clone()).unwrap();
    b.follow_once().unwrap();
    c.follow_once().unwrap();
    put(&sa.worktree, "notes.txt", "two", 1_700_000_100);
    a.publish_all().unwrap();
    b.follow_once().unwrap();
    c.follow_once().unwrap();
    assert_eq!(fs::read_to_string(sc.worktree.join("notes.txt")).unwrap(), "two");
    put(&sc.worktree, "notes.txt", "one", 1_700_000_200);
    c.publish_all().unwrap();
    settle(&mut [&mut a, &mut b, &mut c], 3);
    for who in [&sa, &sb, &sc] { assert_eq!(fs::read_to_string(who.worktree.join("notes.txt")).unwrap(), "one", "{:?}", who.origin); }
}
''')
    print(E_T,"changed")
else: print(E_T,"already applied")
