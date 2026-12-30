"""⏸️ Writes the fixture cases and the tests of the disk-collection pause into healer-collect-pause-stage (run once, on the freshly started stage). Never touches live."""
import json,os
H=os.path.expanduser('~/.local/share/semio/healer-collect-pause-stage/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/')
def edit(name,old,new):
    t=open(H+name,encoding='utf-8').read();assert t.count(old)==1,(name,old,t.count(old));open(H+name,'w',encoding='utf-8').write(t.replace(old,new))
F='🧪️tests/🧫️fixtures/🔣️.json'
d=json.load(open(H+F,encoding='utf-8'))
base=next(c for c in d['plan'] if c['name']=='a disk below the floor is collected')
NOW,HOUR,G=base['nowMs'],3600000,1073741824
step=base['expected'][0]
def case(name,hours,row,free,collect):
    t=json.loads(json.dumps(base['targets'][0]));t['status']['diskFreeBytes']=free*G
    e=json.loads(json.dumps(step));e['reason']['params']['free']=str(free)
    c={**base,'name':name,'history':{'g1-m02|collect-disk':NOW-int(hours*HOUR)},'targets':[t],'expected':[e] if collect else []}
    if row is not None:c['collections']={'g1-m02':{'emptyInRow':row,'freeAfterBytes':10*G}}
    return c
plans=[
 case('one empty disk collection keeps the normal cool-down',1,1,10,True),
 case('two empty disk collections in a row pause the third for two hours',1.5,2,10,False),
 case('after two hours the third disk collection runs',2,2,10,True),
 case('three empty disk collections in a row pause for four hours',3.9,3,10,False),
 case('after four hours the fourth disk collection runs',4,3,10,True),
 case('the pause of the disk collection ends at eight hours',8,9,10,True),
 case('nine empty disk collections still wait seven hours later',7,9,10,False),
 case('two GiB less free than after the last collection end the pause',1,3,8,True),
 case('one GiB less free than after the last collection keeps the pause',1,3,9,False),
 case('a woken disk collection still waits out the normal cool-down',0.5,3,8,False),
 case('after a disk collection that freed space, timed out or did not run the normal cool-down holds',1,0,10,True)]
def wait(name,last,free,hours):return {'name':name,'last':None if last is None else {'emptyInRow':last[0],'freeAfterBytes':last[1]},'freeBytes':free,'expectedWaitMilliseconds':hours*HOUR}
waits=[wait('no collection yet',None,10*G,1),wait('none empty',(0,10*G),10*G,1),wait('one empty',(1,10*G),10*G,1),wait('two in a row',(2,10*G),10*G,2),wait('three in a row',(3,10*G),10*G,4),wait('four in a row',(4,10*G),10*G,8),wait('five in a row stay at the maximum',(5,10*G),10*G,8),wait('a long row stays at the maximum',(100,10*G),10*G,8),wait('more free space keeps the pause',(3,10*G),12*G,4),wait('exactly the wake bytes less wake',(3,10*G),8*G,1),wait('one byte short of the wake bytes keeps the pause',(3,10*G),8*G+1,4),wait('unknown free space keeps the pause',(3,10*G),None,4),wait('unknown free space after the collection keeps the pause',(3,None),1*G,4)]
def row(name,last,failed,freed,before,timed,expected):return {'name':name,'last':None if last is None else {'emptyInRow':last[0],'freeAfterBytes':last[1]},'collection':{'failed':failed,'freedBytes':freed,'freeBeforeBytes':before,'timedOut':timed},'expected':expected}
rows=[row('the first empty answer',None,True,0,10*G,False,1),row('a further empty answer',(1,10*G),True,int(0.8*G),10*G,False,2),row('freed one byte below the limit',(2,10*G),True,G-1,10*G,False,3),row('freed the limit ends the row',(3,10*G),True,G,10*G,False,0),row('a collection that reached the floor ends the row',(3,10*G),False,0,10*G,False,0),row('a timed out collection is a fault',(3,10*G),True,0,10*G,True,0),row('a collection that did not run is a fault',(3,10*G),True,None,None,False,0),row('after a filled disk the row starts again',(3,10*G),True,0,8*G,False,1),row('a little more filled continues the row',(3,10*G),True,0,9*G,False,4),row('unknown free space before continues the row',(3,10*G),True,0,None,False,4)]
def block(value,pad):return '\n'.join(pad+l for l in json.dumps(value,ensure_ascii=False,indent=1).split('\n'))
edit(F,'\n ],\n "lease"',',\n'+',\n'.join(block(c,'  ') for c in plans)+'\n ],\n "lease"')
t=open(H+F,encoding='utf-8').read().rstrip();assert t.endswith(']\n}')
open(H+F,'w',encoding='utf-8').write(t[:-2]+',\n "collectWait": [\n'+',\n'.join(block(c,'  ') for c in waits)+'\n ],\n "collectInRow": [\n'+',\n'.join(block(c,'  ') for c in rows)+'\n ]\n}\n')
S='🧬️schema/🔣️.json'
edit(S,'"required": ["version", "plan", "lease", "assign", "shapeRefused", "directMode"],','"required": ["version", "plan", "lease", "assign", "shapeRefused", "directMode", "collectWait", "collectInRow"],')
edit(S,'"targets": {"type": "array", "items": {"$ref": "#/definitions/Target"}}, "expected": {"type": "array"}','"targets": {"type": "array", "items": {"$ref": "#/definitions/Target"}}, "collections": {"type": "object", "additionalProperties": {"$ref": "#/definitions/CollectLast"}}, "expected": {"type": "array"}')
edit(S,'        "directMode": {','''        "collectWait": {"description": "EN: The wait after the last disk collection of a peer. DE: Die Wartezeit nach der letzten Plattensammlung eines Peers.", "type": "array", "items": {"type": "object", "additionalProperties": false, "required": ["name", "last", "freeBytes", "expectedWaitMilliseconds"], "properties": {"name": {"type": "string"}, "last": {"oneOf": [{"type": "null"}, {"$ref": "#/definitions/CollectLast"}]}, "freeBytes": {"type": ["integer", "null"]}, "expectedWaitMilliseconds": {"type": "integer"}}}},
        "collectInRow": {"description": "EN: How many empty disk collections in a row a peer has after a collection. DE: Wie viele leere Plattensammlungen in Folge ein Peer nach einer Sammlung hat.", "type": "array", "items": {"type": "object", "additionalProperties": false, "required": ["name", "last", "collection", "expected"], "properties": {"name": {"type": "string"}, "last": {"oneOf": [{"type": "null"}, {"$ref": "#/definitions/CollectLast"}]}, "collection": {"type": "object", "additionalProperties": false, "required": ["failed", "freedBytes", "freeBeforeBytes", "timedOut"], "properties": {"failed": {"type": "boolean"}, "freedBytes": {"type": ["integer", "null"]}, "freeBeforeBytes": {"type": ["integer", "null"]}, "timedOut": {"type": "boolean"}}}, "expected": {"type": "integer", "minimum": 0}}}},
        "directMode": {''')
edit(S,'    "Fixture": {','''    "CollectLast": {"description": "EN: What the healers keep of the last disk collection of a peer, read from the shared audit (`detail.emptyInRow`, `detail.collect.freeAfterBytes` of its terminal row): how many empty answers in a row it ended and the free space after it. DE: Was die Healer von der letzten Plattensammlung eines Peers behalten: wie viele leere Antworten in Folge und der freie Platz danach.", "type": "object", "additionalProperties": false, "required": ["emptyInRow", "freeAfterBytes"], "properties": {"emptyInRow": {"type": "integer", "minimum": 0}, "freeAfterBytes": {"type": ["integer", "null"]}}},
    "Fixture": {''')
U='🧪️tests/🟦️.ts'
edit(U,'healCollectBlockedV1,healCollectSummaryV1,','healCollectBlockedV1,healCollectSummaryV1,healCollectInRowV1,healCollectWaitV1,')
edit(U,' for(const row of fixture.assign)expect(healAssigneesV1(row.target,row.healers,row.count)).toEqual(row.expected);\n',''' for(const row of fixture.assign)expect(healAssigneesV1(row.target,row.healers,row.count)).toEqual(row.expected);
 for(const row of fixture.collectWait)expect([row.name,healCollectWaitV1(row.last,row.freeBytes)]).toEqual([row.name,row.expectedWaitMilliseconds]);
 for(const row of fixture.collectInRow)expect([row.name,healCollectInRowV1(row.last,row.collection)]).toEqual([row.name,row.expected]);
''')
t=open(H+U,encoding='utf-8').read()
open(H+U,'w',encoding='utf-8').write(t.rstrip('\n')+'''

test("healers that take turns pause a disk collection that frees nothing, say so once per pause and wake it when the disk fills",async()=>{
 const store=temporary(),started=Date.now(),origin=join(store,"v1","origins","g1-m07"),gib=1_073_741_824,hour=3_600_000,directories={"g1-m01":temporary(),"g1-m02":temporary()};
 mkdirSync(origin,{recursive:true});writeFileSync(join(origin,"attest.json"),JSON.stringify({wallMs:started,daemonDigest:""}));
 let free=10*gib,collects=0,answer:"empty"|"silent"|"timed-out"="empty";
 const call=async(input:{verb:string})=>{
  if(input.verb==="status")return {status:0,answer:{ok:true,result:{version:1,platform:"macos",wallMs:Date.now(),uptimeSeconds:1,load:0,diskFreeBytes:free,bootVersion:1,replicaPid:1,stopped:[],zombies:[]}}};
  collects++;
  if(answer==="silent")return {status:255,answer:undefined,error:""};
  return {status:1,answer:{ok:false,verb:"collect",notice:{en:"freed nothing",de:"nichts freigegeben"},result:{floorBytes:24*gib,freeBeforeBytes:free,freeAfterBytes:free,freedBytes:0,reached:false,steps:[{tier:1,name:"run-logs",bytes:0,files:0,...answer==="timed-out"?{note:"timed out"}:{}}],blocked:[{name:"worktree-source",bytes:19*gib,reason:"census-only"}]}}};
 };
 let clock=started;
 const real=Date.now;
 const round=async(self:"g1-m01"|"g1-m02",after:number)=>{clock+=after;writeFileSync(join(origin,"attest.json"),JSON.stringify({wallMs:clock,daemonDigest:""}));Date.now=()=>clock;try{return (await healRoundV1({storeRoot:store,self,directory:directories[self],roster:[entry(self),entry("g1-m07")],revocations:{version:1,entries:[]},pinned:null,call,settleMs:1,nowMs:clock})).rows.filter(row=>row.action==="collect-disk");}finally{Date.now=real;}};
 const outcomes=(rows:readonly any[])=>rows.map(row=>row.outcome);
 expect(outcomes(await round("g1-m01",0))).toEqual(["started","failed"]);
 const second=await round("g1-m02",hour);
 expect(outcomes(second)).toEqual(["started","failed","held"]);
 expect(second[1]!.detail.emptyInRow).toBe(2);
 expect(second[2]!.notice.key).toBe("heal.collect-paused");
 expect(second[2]!.notice.en).toContain("worktree-source 19.0 GiB (census-only)");
 expect(second[2]!.notice.en).toContain(new Date(second[0]!.atMs+2*hour).toISOString().slice(0,16));
 expect(second[2]!.notice.de).toContain("freigegeben");
 expect(outcomes(await round("g1-m01",hour))).toEqual([]);
 expect(outcomes(await round("g1-m02",0.5*hour))).toEqual([]);
 expect(outcomes(await round("g1-m01",0.5*hour))).toEqual(["started","failed","held"]);
 free=8*gib;
 const woken=await round("g1-m02",hour);
 expect(outcomes(woken)).toEqual(["started","failed"]);
 expect(woken[1]!.detail.emptyInRow).toBe(1);
 expect(outcomes(await round("g1-m01",hour))).toEqual(["started","failed","held"]);
 answer="timed-out";
 const timed=await round("g1-m02",2*hour);
 expect(outcomes(timed)).toEqual(["started","failed"]);
 expect(timed[1]!.detail.emptyInRow).toBe(0);
 answer="silent";
 expect(outcomes(await round("g1-m01",hour))).toEqual(["started","failed"]);
 expect(outcomes(await round("g1-m02",hour))).toEqual(["started","failed"]);
 expect(collects).toBe(8);
 for(const row of [...second,...woken,...timed])expect(validate("AuditRow",row)).toBe(true);
});

test("a fault that frees nothing is collected again every hour and a long pause survives a long audit",()=>{
 const store=temporary(),directory=temporary(),now=Date.now(),file=healStorePathsV1(store).audit("g1-m01");
 mkdirSync(dirname(file),{recursive:true});
 const row=(atMs:number,action:string,outcome:string,detail?:unknown)=>JSON.stringify({version:1,atMs,healer:"g1-m01",peer:"g1-m07",action,outcome,notice:{key:"heal.done",params:{},en:"x",de:"x"},...detail===undefined?{}:{detail}});
 writeFileSync(file,`${[row(now-7*3_600_000,"collect-disk","started"),row(now-7*3_600_000+1,"collect-disk","failed",{emptyInRow:4,collect:{freeAfterBytes:5}}),...Array.from({length:900},(_,index)=>row(now-3_600_000+index,"resume-agents","done"))].join("\\n")}\\n`);
 const read=healHistoryV1(directory,now,store);
 expect(read.history["g1-m07|collect-disk"]).toBe(now-7*3_600_000);
 expect(read.collections["g1-m07"]).toEqual({emptyInRow:4,freeAfterBytes:5});
});
''')
