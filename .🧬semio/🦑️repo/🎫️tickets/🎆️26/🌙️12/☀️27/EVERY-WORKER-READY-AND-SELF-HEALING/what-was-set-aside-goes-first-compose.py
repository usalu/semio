import os,json,hashlib
R="/Users/ueli/Documents/semio"
M="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh"
E=M+"/🚨️emergency";Q=E+"/🧪️tests"
S=os.path.expanduser("~/.local/share/semio/what-was-set-aside-goes-first-stage")
RED=os.path.expanduser("~/.local/share/semio/what-was-set-aside-goes-first-red-CHECK-ONLY-stage")
texts={};bases={}
def load(rel):
    if rel not in texts:
        b=open(R+"/"+rel,"rb").read();bases[rel]=hashlib.sha256(b).hexdigest();texts[rel]=b.decode()
def sub(rel,old,new,count=1):
    load(rel);n=texts[rel].count(old);assert n==count,(rel,old[:80],n);texts[rel]=texts[rel].replace(old,new)

P=E+"/🟨️.mjs"
sub(P,"otherwise, largest first, every item is kept","otherwise, what is already set aside (kind `retained`) first and then the rest, each largest first, every item is kept")
sub(P,"(`held`, `leased`, `holders-unknown`, `leases-unknown`)","(`held`, `leased`, `holders-unknown`, `leases-unknown`; an unreadable lease directory does not keep what `emergencyUnnamedV1` says no lease can name)")
sub(P,"/** 🧮️ The pure plan:","""/** 🕳️ Whether no lease can name an item: one already set aside (kind `retained`) and not mounted has a new name, and a lease names a partition by its path. */
const emergencyUnnamedV1=item=>item.kind==="retained"&&!item.mounted;

/** 🧮️ The pure plan:""")
sub(P," for(const item of [...input.items].sort((left,right)=>right.bytes-left.bytes||(left.id<right.id?-1:1))){",""" for(const item of [...input.items].sort((left,right)=>(right.kind==="retained")-(left.kind==="retained")||right.bytes-left.bytes||(left.id<right.id?-1:1))){""")
sub(P,"""  else if(item.leased===null)row("keep","leases-unknown");""","""  else if(item.leased===null&&!emergencyUnnamedV1(item))row("keep","leases-unknown");""")
sub(P,"taken=holders!==null&&leased===false&&(holders.length===0||critical),","taken=holders!==null&&(leased===false||leased===null&&emergencyUnnamedV1({kind:row.kind,mounted}))&&(holders.length===0||critical),")
sub(P,"""   if(fresh===null||currentLeases===null)return false;""","""   if(fresh===null||currentLeases===null&&!emergencyUnnamedV1(item))return false;""")
sub(P,"""&&!emergencyLeaseLiveV1(item.names,policy.leaseResourcePrefix,currentLeases.held,currentLeases.queued);""","""&&(currentLeases===null||!emergencyLeaseLiveV1(item.names,policy.leaseResourcePrefix,currentLeases.held,currentLeases.queued));""")

D=E+"/🟨️.d.mts"
load(D)

N=M+"/🟨️.mjs"
sub(N,"""  {name:"repository-partitions",tier:11,mode:"emergency",roots:[],worktree},
  {name:"rust-contents",tier:12,mode:"reclaim",roots:[],worktree,home},
""","""  {name:"rust-contents",tier:11,mode:"reclaim",roots:[],worktree,home},
  {name:"repository-partitions",tier:12,mode:"emergency",roots:[],worktree},
""")

C=M+"/🧬️schema/🔣️.json"
sub(C,"under the hard floor, largest first:" if False else "solange der freie Platz unter der harten Untergrenze lag, die größte zuerst.","solange der freie Platz unter der harten Untergrenze lag, schon beiseitegelegte Reste zuerst, dann die übrigen, jeweils die größten zuerst.")
sub(C,"while the free space was below the hard floor, largest first:","while the free space was below the hard floor, set-aside leftovers first, then the rest, each largest first:")

K=Q+"/🧫️fixtures/🔣️.json"
G=2**30
def item(i,kind,gib,holders=(),leased=False,mounted=False):
    return {"id":i,"kind":kind,"bytes":int(gib*G),"exists":True,"mounted":mounted,"holders":None if holders is None else list(holders),"leased":leased,"cancellable":None}
def took(i,action="empty"):return {"id":i,"action":action,"reason":"taken","immediate":True}
def kept(i,reason):return {"id":i,"action":"keep","reason":reason,"immediate":False}
def case(name,free,items,expect,projected):
    return {"name":name,"free":int(free*G),"items":items,"expect":{"active":True,"items":expect,"projected":int(projected*G)},"floorBytes":24*G,"targetBytes":32*G,"critical":False}
new=[
 case("a set-aside leftover goes before a larger partition, which is then not needed",22,[item("rust","partition",20),item("birth-cccc","retained",12.5)],[took("birth-cccc"),{"id":"rust","action":"skip","reason":"not-needed","immediate":False}],34.5),
 case("set-aside leftovers go first, the largest of them first, then the rest largest first",2,[item("rust","partition",20),item("birth-small","retained",1),item("unit-cache","tree",5),item("birth-big","retained",2)],[took("birth-big"),took("birth-small"),took("rust","retain"),took("unit-cache")],30),
 case("a set-aside leftover goes although the leases cannot be read",2,[item("birth-cccc","retained",12.5,leased=None)],[took("birth-cccc")],14.5),
 case("a set-aside leftover with an open file stays although the leases cannot be read",2,[item("birth-cccc","retained",12.5,holders=[7],leased=None)],[kept("birth-cccc","held")],2),
 case("a set-aside leftover with unreadable holders stays",2,[item("birth-cccc","retained",12.5,holders=None,leased=None)],[kept("birth-cccc","holders-unknown")],2),
 case("a mounted leftover stays when the leases cannot be read",2,[item("birth-cccc","retained",12.5,leased=None,mounted=True)],[kept("birth-cccc","leases-unknown")],2),
 case("partitions and trees stay when the leases cannot be read",2,[item("rust","partition",20,leased=None),item("unit-cache","tree",5,leased=None)],[kept("rust","leases-unknown"),kept("unit-cache","leases-unknown")],2),
]
block=",\n".join("\n".join("  "+l for l in json.dumps(c,indent=1,ensure_ascii=False).split("\n")) for c in new)
sub(K,'\n  }\n ],\n "holders": [','\n  },\n'+block+'\n ],\n "diskSteps": ["local-snapshots", "tool-caches", "replica-leftovers", "rust-contents", "repository-partitions"],\n "holders": [')
load(K)
def step(i,action,reason,imm):
    return '     {\n      "id": "%s",\n      "action": "%s",\n      "reason": "%s",\n      "immediate": %s\n     }'%(i,action,reason,"true" if imm else "false")
sub(K,step("products","retain","taken",True)+",\n"+step("birth-bbbb","empty","taken",True),step("birth-bbbb","empty","taken",True)+",\n"+step("products","retain","taken",True))

O=Q+"/🐍️oracle/🐍️.py"
sub(O,"lease file name) with the Python standard library only","lease file name, order of the disk steps as the collector source declares it) with the Python standard library only")
sub(O,"""    for it in sorted(case["items"],key=lambda i:(-i["bytes"],i["id"])):
""","""    largest=sorted(case["items"],key=lambda i:(-i["bytes"],i["id"]))
    for it in [i for i in largest if i["kind"]=="retained"]+[i for i in largest if i["kind"]!="retained"]:
        nameable=it["kind"]!="retained" or it["mounted"]
""")
sub(O,'''        elif it["leased"] is None: row("keep","leases-unknown")''','''        elif it["leased"] is None and nameable: row("keep","leases-unknown")''')
sub(O,"""for line in bad: print(line)""","""with open(os.path.join(HERE,"..","..","..","🟨️.mjs"),encoding="utf-8") as source: declared=re.findall(r'\\{name:"([a-z-]+)",tier:(\\d+),',source.read())
ordered=[name for name,_ in sorted(declared,key=lambda row:int(row[1]))]
if ordered[-len(F["diskSteps"]):]!=F["diskSteps"]: bad.append("disk steps: "+",".join(ordered))

for line in bad: print(line)""")

W=E+"/🧽️reclaim/🧪️tests/🟦️.ts"
sub(W,'["local-snapshots","tool-caches","replica-leftovers","repository-partitions","rust-contents"]','["local-snapshots","tool-caches","replica-leftovers","rust-contents","repository-partitions"]')

T=Q+"/🟦️.ts"
sub(T,"and keeps a mounted volume aside until the next restart;","and keeps a mounted volume aside until the next restart; what is already set aside is finished first, needs no lease answer while it is not mounted, and the idle Rust lanes go before a whole partition;")
sub(T,"meshCollectV1,meshNoticeV1,","meshCollectV1,meshDiskPlanV1,meshNoticeV1,")
load(T)
texts[T]=texts[T].rstrip("\n")+"""

const leftover=(worktree:string,bytes:number)=>{const path=join(worktree,".cache","b",meshPolicyV1.disk.retainedBirthPrefix+"0123456789abcdef01234567");file(join(path,"m","u","left.bin"),bytes);return path;};
const unreadableLeases=(worktree:string)=>file(join(worktree,policy.nativeRoot,...policy.leasePartitionDirectory,policy.leaseReceipt),20);
const round=(extra:Partial<EmergencyPortsV1>&{rows?:{pid:number;command:string;path:string}[];mounts?:{device:string;path:string}[]}={},blind=false,open?:(path:string)=>{pid:number;command:string;path:string}[])=>{
 const worktree=build(),root=join(worktree,".cache","b"),partition=join(root,"r"),aside=leftover(worktree,3_000_000);
 file(join(partition,"m","u","unit.bin"),6_000_000);if(blind)unreadableLeases(worktree);
 const {ports}=fake(worktree,{...extra,...open===undefined?{}:{rows:open(aside)}});
 const done=emergencyCollectV1(request(worktree),{...ports,free:()=>existsSync(join(aside,"m","u","left.bin"))?22*GIB:33*GIB});
 return{done,partition,aside,row:(id:string)=>done.rows.find(item=>item.id===id)!,id:meshPolicyV1.disk.retainedBirthPrefix+"0123456789abcdef01234567"};
};

test("a round finishes what was set aside before it touches a larger partition, which is then not needed",()=>{
 const {done,partition,aside,row,id}=round();
 expect(done.rows[0]).toMatchObject({id,kind:"retained",state:"removed"});
 expect(row("rust")).toMatchObject({state:"not-needed",freedBytes:0});
 expect(existsSync(aside)).toBe(false);expect(existsSync(join(partition,"m","u","unit.bin"))).toBe(true);
});

test("a round with unreadable leases finishes the set-aside leftover and keeps every partition",()=>{
 const {partition,aside,row,id}=round({},true);
 expect(row(id)).toMatchObject({state:"removed",key:"mesh.emergency-removed"});expect(existsSync(aside)).toBe(false);
 expect(existsSync(join(partition,"m","u","unit.bin"))).toBe(true);
 const full=build(),kept=emergencyCollectV1(request(full),(unreadableLeases(full),fake(full).ports));
 expect(Object.values(states(kept.rows))).toEqual(kept.rows.map(()=>"kept"));expect(new Set(kept.rows.map(item=>item.key))).toEqual(new Set(["mesh.emergency-leases-unknown"]));
});

test("with unreadable leases an open file, a mount and a changed identity still keep a set-aside leftover",()=>{
 const held=round({},true,path=>[{pid:4242,command:"node",path:join(path,"m","u","left.bin")}]);
 expect(held.row(held.id)).toMatchObject({state:"kept",key:"mesh.emergency-held"});expect(existsSync(held.aside)).toBe(true);
 const worktree=build(),aside=leftover(worktree,1000);unreadableLeases(worktree);
 const mounted=emergencyCollectV1(request(worktree),fake(worktree,{mounts:[{device:"/dev/disk9s1",path:join(aside,"m")}]}).ports);
 expect(mounted.rows.find(item=>item.kind==="retained")).toMatchObject({state:"kept",key:"mesh.emergency-leases-unknown"});expect(existsSync(aside)).toBe(true);
 let looks=0;const moved=round({stamp:path=>path.includes("birth-")?`1:${++looks}:16877`:emergencyPortsV1(policy,()=>0).stamp(path)},true);
 expect(moved.row(moved.id).state).toBe("kept");expect(existsSync(moved.aside)).toBe(true);
});

test("the idle Rust lanes go before the partitions, and a partition is not looked at once they reach the target",()=>{
 expect(meshDiskPlanV1("macos",{HOME:temporary()}).filter(row=>row.tier!==null).sort((left,right)=>left.tier!-right.tier!).map(row=>row.name).slice(-vectors.diskSteps.length)).toEqual(vectors.diskSteps);
 const home=temporary(),entry=join(home,"entry"),directory=join(home,"mesh"),worktree=build(),now=Date.now(),old=now-3*3_600_000,lane=join(worktree,".cache","b","r","m","u","l","old-lane");
 mkdirSync(directory,{recursive:true});mkdirSync(entry,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree,bootVersion:30}));
 file(join(lane,"f"),1000,old);age(lane,old);
 const environment={...process.env,HOME:home,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_DIR:directory,XDG_DATA_HOME:join(home,"nowhere"),XDG_CACHE_HOME:join(home,".cache"),LOCALAPPDATA:join(home,"AppData","Local")};
 const done=meshCollectV1(directory,"macos",environment,24*GIB,now,{...noRealCommands,free:()=>existsSync(lane)?2*GIB:40*GIB,emergency:{...noRealCommands.emergency,open:()=>[],mounts:()=>[],attachments:()=>[]}});
 expect(existsSync(lane)).toBe(false);expect(done.steps.map(step=>step.name)).toContain("rust-contents");expect(done.steps.map(step=>step.name)).not.toContain("repository-partitions");
 expect(existsSync(join(worktree,".cache","b","r","m"))).toBe(true);expect(existsSync(join(worktree,".cache","b","p"))).toBe(true);
});
"""
def write(stage,files,ident,title):
    for rel in files:
        p=stage+"/tree/"+rel;os.makedirs(os.path.dirname(p),exist_ok=True);open(p,"w",encoding="utf-8").write(texts[rel])
    json.dump({"version":1,"id":ident,"lane":"agent","title":title,"bases":{r:bases[r] for r in files},"deletes":[],"after":[]},open(stage+"/stage.json","w",encoding="utf-8"),indent=1,ensure_ascii=False)
main=[P,N,C,K,T,O,W]
write(S,main,"what-was-set-aside-goes-first","The disk clean-up finishes what it set aside first, and takes idle Rust lanes before a whole partition")
write(RED,[K,T,O,W],"what-was-set-aside-goes-first-red-CHECK-ONLY","CHECK ONLY, never land: the new tests against live's program")
print("ok")
