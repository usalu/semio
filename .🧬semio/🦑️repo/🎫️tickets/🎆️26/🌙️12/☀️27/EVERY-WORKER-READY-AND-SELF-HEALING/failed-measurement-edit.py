"""✍️ Lays the case and the correction of a-failed-measurement-counts-in-full into its stage. Usage: failed-measurement-edit.py test|gate"""
import hashlib,json,os,shutil,sys
S=os.path.expanduser('~/.local/share/semio/a-failed-measurement-counts-in-full-stage/');R='/Users/ueli/Documents/semio/'
H='🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/';T=H+'🧪️tests/🎈️unadmitted-charge/'
def put(p,a,b):
    t=open(S+'tree/'+p,encoding='utf8').read();assert t.count(a)==1,(p,t.count(a),a[:60]);open(S+'tree/'+p,'w',encoding='utf8').write(t.replace(a,b))
if sys.argv[1]=='test':
    s=json.load(open(S+'stage.json'))
    for n in('🟦️.ts','🔣️.json','🐍️.py'):
        os.makedirs(S+'tree/'+T,exist_ok=True);assert not os.path.exists(S+'tree/'+T+n);shutil.copyfile(R+T+n,S+'tree/'+T+n);s['bases'][T+n]=hashlib.sha256(open(R+T+n,'rb').read()).hexdigest()
    json.dump(s,open(S+'stage.json','w'),ensure_ascii=False,indent=1)
    put(T+'🔣️.json',' "cases":[',''' "failedMeasurements":[
  {"name":"a grant last seen below its booking counts in full","reserved":2000,"observed":300,"trimmed":null,"unknown":true,"committed":2000},
  {"name":"a grant last seen at its booking counts in full","reserved":2000,"observed":2000,"trimmed":null,"unknown":true,"committed":2000},
  {"name":"a grant last seen above its booking keeps that figure","reserved":2000,"observed":3000,"trimmed":null,"unknown":false,"committed":3000},
  {"name":"a booking trimmed below the last figure while nothing can be measured falls back to that figure","reserved":2000,"observed":1500,"trimmed":1000,"unknown":false,"committed":1500}
 ],
 "cases":[''')
    put(T+'🐍️.py','import pathlib\n','import pathlib\nimport sys\n')
    put(T+'🐍️.py','for case in corpus["cases"]:','''if sys.argv[1:] == ["failed-measurements"]:
    for row in corpus["failedMeasurements"]:
        booked = row["reserved"] if row["trimmed"] is None else row["trimmed"]
        print(json.dumps([row["observed"] <= booked, max(booked, row["observed"])]))
    sys.exit(0)

for case in corpus["cases"]:''')
    put(T+'🟦️.ts','const held=async(observe:()=>Promise<number|null>,seen:(row:()=>HostGrantV1)=>Promise<void>):Promise<void>=>{','const held=async(observe:()=>Promise<number|null>,seen:(row:()=>HostGrantV1,shrink:(target:number)=>Promise<number>)=>Promise<void>):Promise<void>=>{')
    put(T+'🟦️.ts','},async()=>seen(()=>JSON.parse(readFileSync(join(directory,"grants",`${id}.json`),"utf8")) as HostGrantV1));','},async handle=>seen(()=>JSON.parse(readFileSync(join(directory,"grants",`${id}.json`),"utf8")) as HostGrantV1,async target=>handle.shrink!(target)));')
    put(T+'🟦️.ts','test("a grant that was never measured is not marked unreadable"','''test("a failed measurement never charges less than the last one, as the independent Python oracle says",async()=>{
 const done=Bun.spawnSync([testPythonV1()??Bun.which("python3")??"python3","-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),"failed-measurements"]);
 expect(done.stderr.toString()).toBe("");
 expect(done.stdout.toString().trim().split("\\n").map(line=>JSON.parse(line) as unknown)).toEqual(corpus.failedMeasurements.map(row=>[row.unknown,row.committed]));
 for(const row of corpus.failedMeasurements){
  let answer:()=>Promise<number|null>=async()=>row.observed,failed=0;
  await held(()=>answer(),async(read,shrink)=>{
   expect(read().reservedMegabytes).toBe(row.reserved);
   expect(await until(()=>read().observedMegabytes===row.observed)).toBe(true);
   answer=async()=>{failed++;return null;};
   expect(await until(()=>failed>2)).toBe(true);
   if(row.trimmed!==null){expect(read().footprintUnknown).toBe(true);expect(await shrink(row.trimmed)).toBe(row.reserved-row.trimmed);}
   const grant=read(),committed=():number=>{const seen=read();return hostChargeViewV1(fast,host(),[seen],Date.now()).committedOf(seen);};
   expect([row.name,grant.footprintUnknown===true,committed()]).toEqual([row.name,row.unknown,row.committed]);
   const before=failed;expect(await until(()=>failed>before+2)).toBe(true);
   expect([row.name,read().footprintUnknown===true,committed()]).toEqual([row.name,row.unknown,row.committed]);
  });
 }
});

test("a grant that was never measured is not marked unreadable"''')
else:
    G=H+'🎫️gate/🟦️.ts'
    put(G,' const publish=(next:HostGrantV1):void=>{if(holding){',''' const measuredAbove=(row:HostGrantV1):boolean=>typeof row.observedMegabytes==="number"&&row.observedMegabytes>row.reservedMegabytes;
 const publish=(asked:HostGrantV1):void=>{const{footprintUnknown:_,...known}=asked,next=measuredAbove(asked)?known:asked;if(holding){''')
    put(G,'  if(state.footprintUnknown!==true)publish({...state,footprintUnknown:true});','  if(state.footprintUnknown!==true&&!measuredAbove(state))publish({...state,footprintUnknown:true});')
