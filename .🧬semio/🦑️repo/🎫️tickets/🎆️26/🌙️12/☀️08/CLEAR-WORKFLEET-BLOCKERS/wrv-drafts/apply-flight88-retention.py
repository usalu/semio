import json,sys
B=sys.argv[1];DRY="--dry" in sys.argv;R=B+"/🔁️replica";C=B+"/🗜️compaction";TP=B+"/🗺️topology";A=B+"/🩺️attest"
missing=[]
def rd(p):return open(p,encoding="utf8").read()
def wr(p,t):open(p,"w",encoding="utf8").write(t)
def edit(p,old,new,count=1):
    t=rd(p)
    if new in t:return
    if t.count(old)!=count:missing.append((p.split("shared-worktree/")[-1],old[:70],t.count(old)));return
    if not DRY:wr(p,t.replace(old,new))
ts=C+"/🟦️.ts";rs=C+"/🦀️.rs"
edit(ts,'  if(retirements[origin]?.retired===true)ignored[origin]="retired";\n  else if(now-wallMs>staleMilliseconds)','  if(now-wallMs>staleMilliseconds)')
edit(ts,'value.capabilities.includes("snapshot-resume"))found.add(origin)','value.capabilities.includes("journal-gap-jump"))found.add(origin)')
edit(ts,"declares the capability `snapshot-resume` (new code sets it)","declares the capability `journal-gap-jump` (a replica of that code jumps over a journal gap to the newest snapshot; plain `snapshot-resume` does not suffice, because a replica that only resumes a snapshot at start cannot cross a segment that was removed under its cursor)")
edit(ts,"a holder that attests `snapshot-resume` and is `behindEvents`","a holder that attests `journal-gap-jump` and is `behindEvents`")
edit(ts,"staleHours:12,catchUpEvents:20_000","staleHours:168,catchUpEvents:20_000")
edit(ts,"snapshots:number}>;\n\n/** 🪤️","snapshots:number;held?:Readonly<Record<string,Readonly<{holder:string;segment:number}>>>}>;\n\n/** 🪤️")
edit(ts,"an origin whose attestation is fresh and has synchronisation on blocks with the cursors it attested","an origin whose attestation is fresh (a retired origin included: retirement does not make a machine that still attests stop needing its journal) and has synchronisation on blocks with the cursors it attested")
edit(rs,"        if retired(store, &origin) { ignored.insert(origin, Blocker::Retired); }\n        else if now - wall > stale_ms","        if now - wall > stale_ms")
edit(rs,'item == "snapshot-resume")))','item == "journal-gap-jump")))')
edit(rs,"declares the capability `snapshot-resume` (a replica of that code resumes from the newest snapshot, so the retirement need not wait for it)","declares the capability `journal-gap-jump` (a replica of that code jumps over a journal gap to the newest snapshot, so the retirement need not wait for it; plain `snapshot-resume` does not suffice)")
edit(rs,'"snapshots": pruned}))?;','"snapshots": pruned, "held": held_of(&plan)}))?;')
edit(rs,"/// 🍯️ Decides which journal segments may be removed: a segment goes when","/// 🧱️ The origins whose journal the retirement left standing and the holder that kept it: `{origin: {holder, segment}}`, the floor being the first segment kept.\nfn held_of(plan: &RetirementPlan) -> Value {\n    Value::Object(plan.origins.iter().filter_map(|(origin, item)| item.holder.as_ref().map(|holder| (origin.clone(), json!({\"holder\": holder, \"segment\": item.limit})))).collect())\n}\n\n/// 🍯️ Decides which journal segments may be removed: a segment goes when")
edit(rs,"&& count(&record[\"snapshots\"])\n}","&& count(&record[\"snapshots\"]) && record.get(\"held\").is_none_or(|held| held.as_object().is_some_and(|map| map.iter().all(|(origin, item)| is_origin(origin) && item[\"holder\"].as_str().is_some_and(is_origin) && count(&item[\"segment\"]))))\n}")
op=R+"/🧮️operations/🟦️.ts"
edit(op,"pendingBytes:reclaimed.pendingBytes},snapshots});\n   sink({version:1,event:\"compacted\"","pendingBytes:reclaimed.pendingBytes},snapshots,held:Object.fromEntries(Object.entries(plan.origins).filter(([,item])=>item.holder!==null).map(([name,item])=>[name,{holder:item.holder!,segment:item.limit}]))});\n   sink({version:1,event:\"compacted\"")
sp=C+"/🧬️schema/🔣️.json"
if not DRY:
    s=json.loads(rd(sp));rec=s["definitions"]["Record"]
    if "held" not in rec["properties"]:
        rec["properties"]["held"]={"description":"EN: the origins whose journal the last applied compaction left standing, with the holder (the origin whose attested cursor kept it) and the first segment kept; empty when nothing was held back. DE: die Ursprünge, deren Journal die letzte angewendete Verdichtung stehen ließ, mit dem Halter (der Ursprung, dessen bestätigter Cursor es hielt) und dem ersten behaltenen Segment; leer, wenn nichts zurückgehalten wurde.","type":"object","additionalProperties":{"type":"object","additionalProperties":False,"required":["holder","segment"],"properties":{"holder":{"$ref":"#/definitions/OriginId"},"segment":{"$ref":"#/definitions/Count"}}}}
        wr(sp,json.dumps(s,ensure_ascii=False,indent=2)+"\n")
for p,old,new in [(B+"/🗺️topology/🔣️.json",'"staleHours": 12','"staleHours": 168'),(TP+"/🧪️tests/🧫️fixtures/🔣️.json",'"staleHours": 12','"staleHours": 168'),(TP+"/🧪️tests/🐍️.py",'"staleHours":12','"staleHours":168')]:edit(p,old,new)
att=A+"/🩺️attester/🦀️.rs"
edit(att,'"capabilities": ["snapshot-resume"]','"capabilities": ["snapshot-resume", "journal-gap-jump"]',2)
t=C+"/🧪️tests/🟦️.ts"
edit(t,' expect(held.ignored.y).toBe("retired");expect(held.origins.x!.segments).toEqual([0,1]);\n await verify("y retired");',' expect(held.ignored.y).toBeUndefined();expect(held.origins.x).toMatchObject({segments:[],holder:"y"});\n await writeAttestationV1(store,attestationOf("y",now-13*hour,{x:{segment:0,bytes:0}}));\n held=await plan(ref.cursors);\n expect(held.ignored.y).toBe("stale");expect(held.origins.x!.segments).toEqual([0,1]);\n await verify("y retired");')
edit(t,'test("a live holder that declares `snapshot-resume` and','test("a live holder that declares `journal-gap-jump` and')
edit(t,' await writeAttestationV1(store,{...attestationOf("y",now,{x:{segment:0,bytes:0}}),capabilities:["snapshot-resume"]});\n const behind',' await writeAttestationV1(store,{...attestationOf("y",now,{x:{segment:0,bytes:0}}),capabilities:["snapshot-resume"]});\n expect((await plan(1000)).origins.x).toMatchObject({segments:[],holder:"y"});\n await writeAttestationV1(store,{...attestationOf("y",now,{x:{segment:0,bytes:0}}),capabilities:["snapshot-resume","journal-gap-jump"]});\n const behind')
rt=C+"/🧪️tests/🦀️.rs"
edit(rt,'    record["capabilities"] = json!(["snapshot-resume"]);\n    fs::write(&file, record.to_string()).unwrap();\n    let far','    record["capabilities"] = json!(["snapshot-resume"]);\n    fs::write(&file, record.to_string()).unwrap();\n    assert!(plan(Some(1000)).origins["x"].segments.is_empty());\n    record["capabilities"] = json!(["snapshot-resume", "journal-gap-jump"]);\n    fs::write(&file, record.to_string()).unwrap();\n    let far')
edit(rt,'    assert_eq!((retired.ignored["y"], retired.origins["x"].segments.clone()), (Blocker::Retired, vec![0, 1]));\n','    assert!(retired.ignored.get("y").is_none());\n    assert!(retired.origins["x"].segments.is_empty() && retired.origins["x"].holder.as_deref() == Some("y"));\n    attest(&store, "y", at - 13.0 * HOUR, json!({"x": {"segment": 0, "bytes": 0}}), true);\n    let gone = plan(&made.cursors, at, 12.0);\n    assert_eq!((gone.ignored["y"], gone.origins["x"].segments.clone()), (Blocker::Stale, vec![0, 1]));\n')
py=C+"/🧪️tests/🐍️.py"
edit(py,'        if os.path.isfile(retired) and read_json(retired).get("retired") is True: continue\n','')
print("MISSING" if missing else "ANCHORS OK",*missing,sep="\n")
sys.exit(1 if missing else 0)
