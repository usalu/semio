import json,re,sys
B=sys.argv[1];R=B+"/🔁️replica";T=B+"/🎣️tiers"
def rd(p):return open(p,encoding="utf8").read()
def wr(p,t):open(p,"w",encoding="utf8").write(t)
def edit(p,old,new,count=1):
    t=rd(p)
    if new in t:return
    assert t.count(old)==count,(p,old[:60],t.count(old))
    wr(p,t.replace(old,new))
rs=T+"/🦀️.rs"
edit(rs,"pub struct EchoRecord { pub replaced: String, pub applied: String, pub at_ms: u64 }","pub struct EchoRecord { pub replaced: String, pub applied: String, pub at_ms: u64, pub stamp_ms: u64 }")
edit(rs,"pub fn echo_revert_verdict(record: Option<&EchoRecord>, sha256: &str, now_ms: u64,","pub fn echo_revert_verdict(record: Option<&EchoRecord>, sha256: &str, write_ms: u64, now_ms: u64,")
edit(rs,"    if sha256 != record.replaced || sha256 == record.applied { return EchoVerdict::Publish; }\n","    if sha256 != record.replaced || sha256 == record.applied || write_ms > record.stamp_ms { return EchoVerdict::Publish; }\n")
edit(rs,"hold inside the window, restore after it while the replaced content still sits on disk, publish otherwise.","hold inside the window, restore after it while the replaced content still sits on disk, publish otherwise; a write whose file stamp is newer than the stamp the apply left is a fresh local edit, never an echo.")
ts=T+"/🟦️.ts"
edit(ts,"export type EchoRecordV1=Readonly<{replacedSha256:string;appliedSha256:string;atMs:number}>;","export type EchoRecordV1=Readonly<{replacedSha256:string;appliedSha256:string;atMs:number;stampMs:number}>;")
edit(ts,"export function echoRevertVerdictV1(record:EchoRecordV1|null,sha256:string,nowMs:number,","export function echoRevertVerdictV1(record:EchoRecordV1|null,sha256:string,writeMs:number,nowMs:number,")
edit(ts,"if(record===null||sha256!==record.replacedSha256||sha256===record.appliedSha256)return \"publish\";","if(record===null||sha256!==record.replacedSha256||sha256===record.appliedSha256||writeMs>record.stampMs)return \"publish\";")
edit(ts,"every other write, a newer edit included, is published.","every other write, a newer edit included and any write whose file stamp is newer than the stamp the apply left (a fresh local edit), is published.")
edit(T+"/🧪️tests/🟦️.ts","echoRevertVerdictV1(row.record,row.sha256,row.nowMs,","echoRevertVerdictV1(row.record,row.sha256,row.writeMs,row.nowMs,")
edit(T+"/🧪️tests/🪞️echo-and-daemon.ts","echoRevertVerdictV1(row.record,row.sha256,row.nowMs,","echoRevertVerdictV1(row.record,row.sha256,row.writeMs,row.nowMs,")
edit(T+"/🧪️tests/🦀️.rs","at_ms: record[\"atMs\"].as_u64().unwrap() });","at_ms: record[\"atMs\"].as_u64().unwrap(), stamp_ms: record[\"stampMs\"].as_u64().unwrap() });")
edit(T+"/🧪️tests/🦀️.rs","row[\"sha256\"].as_str().unwrap(), row[\"nowMs\"].as_u64().unwrap(), row[\"windowSeconds\"]","row[\"sha256\"].as_str().unwrap(), row[\"writeMs\"].as_u64().unwrap(), row[\"nowMs\"].as_u64().unwrap(), row[\"windowSeconds\"]")
py=T+"/🧪️tests/🐍️.py"
edit(py,"def echo_verdict(record,sha,now,window,held):\n    if record is None or sha!=record[\"replacedSha256\"] or sha==record[\"appliedSha256\"]: return \"publish\"","def echo_verdict(record,sha,write,now,window,held):\n    if record is None or sha!=record[\"replacedSha256\"] or sha==record[\"appliedSha256\"] or write>record[\"stampMs\"]: return \"publish\"")
edit(py,"echo_verdict(case[\"record\"],case[\"sha256\"],case[\"nowMs\"],","echo_verdict(case[\"record\"],case[\"sha256\"],case[\"writeMs\"],case[\"nowMs\"],")
sp=T+"/🧬️schema/🔣️.json"
s=json.loads(rd(sp));case=s["definitions"]["EchoRevertCase"]
if "writeMs" not in case["properties"]:
    case["required"]=sorted(case["required"]+["writeMs"])
    props=case["properties"];rec=props["record"]["anyOf"][1]
    rec["required"]=sorted(rec["required"]+["stampMs"]);rec["properties"]["stampMs"]={"type":"integer","minimum":0}
    new={};
    for k,v in props.items():
        new[k]=v
        if k=="sha256":new["writeMs"]={"type":"integer","minimum":0}
    case["properties"]=new
    case["description"]=case["description"].replace("at `nowMs`: `record`","at `nowMs` whose file carries the stamp `writeMs`: `record`").replace("(null without one),","(null without one; `stampMs` is the file stamp the apply left),").replace("publish: the write goes out;","publish: the write goes out, a write with a stamp newer than `stampMs` is a fresh local edit and always goes out;")
    wr(sp,json.dumps(s,ensure_ascii=False,indent=2)+"\n")
fp=T+"/🧪️tests/🧫️fixtures/🔣️.json"
f=json.loads(rd(fp))
if "writeMs" not in f["echoReverts"][0]:
    for row in f["echoReverts"]:
        if row["record"] is not None:row["record"]["stampMs"]=900
        n={}
        for k,v in row.items():
            n[k]=v
            if k=="sha256":n["writeMs"]=800
        row.clear();row.update(n)
    base=[r for r in f["echoReverts"] if r["name"]=="revert to the replaced content inside the window is held"][0]
    for name,w,v in [("a write with the stamp the apply left is held inside the window",900,"hold"),("a write with a newer stamp than the apply left is a fresh local edit and publishes",901,"publish")]:
        r=json.loads(json.dumps(base));r["name"]=name;r["writeMs"]=w;r["verdict"]=v;f["echoReverts"].append(r)
    wr(fp,json.dumps(f,ensure_ascii=False,indent=1)+"\n")
ef=R+"/⚙️engine/🦀️.rs"
edit(ef,"self.echo_verdict(path, &sha256, wall_ms as u64)","self.echo_verdict(path, &sha256, mtime_ms as u64, wall_ms as u64)")
edit(ef,"fn echo_verdict(&mut self, path: &str, sha256: &str, now_ms: u64) -> EchoVerdict {","fn echo_verdict(&mut self, path: &str, sha256: &str, write_ms: u64, now_ms: u64) -> EchoVerdict {")
edit(ef,"echo_revert_verdict(self.echoes.get(path), sha256, now_ms,","echo_revert_verdict(self.echoes.get(path), sha256, write_ms, now_ms,")
ff=R+"/🛬️engine-follow/🦀️.rs"
edit(ff,"let at_ms = wall(replica.settings()); replica.echoes_mut().insert(path.to_owned(), EchoRecord { replaced: sha256.clone(), applied: applied.to_owned(), at_ms });","let at_ms = wall(replica.settings()); let stamp_ms = fs::metadata(absolute(&replica.settings().worktree, path)).map(|meta| mtime_of(&meta) as u64).unwrap_or(at_ms); replica.echoes_mut().insert(path.to_owned(), EchoRecord { replaced: sha256.clone(), applied: applied.to_owned(), at_ms, stamp_ms });")
edit(R+"/🛬️materialise/🟦️.ts","appliedSha256:entry.sha256!,atMs:seenMs});","appliedSha256:entry.sha256!,atMs:seenMs,stampMs:stamp});")
edit(R+"/🧳️change-sets/🚦️gate/🟦️.ts","appliedSha256:entry.sha256!,atMs:seenMs});","appliedSha256:entry.sha256!,atMs:seenMs,stampMs:stamp});")
tf=R+"/🟦️.ts"
edit(tf,"function echoVerdictOf(replica:ReplicaV1,path:string,sha256:string,nowMs:number)","function echoVerdictOf(replica:ReplicaV1,path:string,sha256:string,writeMs:number,nowMs:number)")
edit(tf,"echoRevertVerdictV1(record,sha256,nowMs,","echoRevertVerdictV1(record,sha256,writeMs,nowMs,")
edit(tf,"echoVerdictOf(replica,entry.path,item.sha256,seenMs)","echoVerdictOf(replica,entry.path,item.sha256,entry.mtimeMs,seenMs)")
print("ok")
