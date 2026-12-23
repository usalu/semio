"""📌️ Counts what a spooled unit takes on disk (raw or packed) against the pin's byte bound, adds the bound as a drain option and the test through the uploader. Argument `test` stops before the packed lookup (red run)."""
import os,sys,shutil,json,hashlib
D=os.path.expanduser('~/.local/share/semio/cache-hits'); R='/Users/ueli/Documents/semio/'
F='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/'
def edit(path,old,new):
    t=open(path).read()
    if new in t: return
    assert t.count(old)==1,(path,old[:70]); open(path,'w').write(t.replace(old,new))
u=D+'/stage-spoolpin/tree/'+F+'🟦️.ts'; test=D+'/stage-spoolpin/tree/'+F+'🧪️tests/🟦️.ts'
if not os.path.exists(test):
    os.makedirs(os.path.dirname(test)); shutil.copyfile(R+F+'🧪️tests/🟦️.ts',test)
    live=open(test,'rb').read(); sha=hashlib.sha256(live).hexdigest(); open(D+'/stage-spoolpin/base/'+sha,'wb').write(live)
    meta=D+'/stage-spoolpin/stage.json'; j=json.load(open(meta)); j['bases'][F+'🧪️tests/🟦️.ts']=sha; json.dump(j,open(meta,'w'),ensure_ascii=False,indent=1)
for name in ['drainUploadsV1','drainPassV1']:
    t=open(u).read(); i=t.index('function '+name+'('); j=t.index('\n',i); line=t[i:j]
    new=line.replace('takeover?:boolean}>','takeover?:boolean;pinMaximumBytes?:number}>')
    assert new!=line or 'pinMaximumBytes?' in line; open(u,'w').write(t[:i]+new+t[j:])
edit(u,'maximumBytes:policy.pinMaximumBytes,','maximumBytes:options.pinMaximumBytes??policy.pinMaximumBytes,')
edit(test,'import {CAS_POLICY_V1} from "../../../../../../🏗️build/🗄️cas/🧬️schema/🟦️.ts";\n','''import {CAS_POLICY_V1} from "../../../../../../🏗️build/🗄️cas/🧬️schema/🟦️.ts";
import {casObjectPathV1} from "../../../../../../🏗️build/🗄️cas/🗃️store/🟦️.ts";
import {casPackedPathV1,packCasFileV1} from "../../../../../../🏗️build/🗄️cas/🗜️packed/🟦️.ts";
import {statSync,unlinkSync} from "node:fs";
''')
case='''test("the pin of the spool is bounded by the bytes its objects take in the host store, raw or packed, oldest unit first",async()=>{
 for(const spare of [-1,0]){
  const cache=await startRemoteCacheServerV1({directory:directory("srv-bytes"),host:"127.0.0.1",port:0,maximumBytes:2**30,maximumEntryBytes:2**28,maximumAgeDays:30,defaultInstance:"main",tokens:{write:"w-token"}});servers.push(cache);
  let open:()=>void=()=>{};const gate=new Promise<void>(done=>{open=done;});
  const proxy=Bun.serve({port:0,async fetch(request){
   if(request.method==="PUT")await gate;
   return fetch(cache.url+new URL(request.url).pathname+new URL(request.url).search,{method:request.method,headers:request.headers,body:request.method==="GET"||request.method==="HEAD"?undefined:await request.arrayBuffer()});
  }});proxies.push(proxy);
  const cas=directory("cas-bytes"),root=directory("cache-bytes");process.env.SEMIO_CAS_ROOT=cas;
  const units=["old","packed","new"].map((name,index)=>{
   const out=directory("out-"+name),library=join(out,`lib${name}.rlib`),localKey=String(index+1).repeat(64);
   writeFileSync(library,name.repeat(65536/name.length));writeFileSync(join(out,`${name}.d`),`${out}/${name}.d: ${out}/lib.rs\\n`);writeFileSync(join(out,"lib.rs"),"\\n");
   const entry=publishUnitV1(root,{key:localKey,crate:name,cwd:out,outDir:out,laneRoot:undefined,outputs:[library,join(out,`${name}.d`)],stdout:"",stderr:"",stampDirectory:undefined})!;
   const digests=[...entry.outputs.map(row=>row.sha256),entry.stdout,entry.stderr].filter((sha):sha is string=>typeof sha==="string");
   return {localKey,out,digests,queuedMs:Date.now()-3000+index*1000};
  });
  for(const digest of units[1]!.digests){const path=casObjectPathV1(cas,digest);if(statSync(path).size>=4096){expect(await packCasFileV1(path,casPackedPathV1(path),statSync(path).size)).toBeGreaterThan(0);unlinkSync(path);}}
  const bytes=(digests:readonly string[])=>[...new Set(digests)].reduce((sum,digest)=>sum+(statSync(casObjectPathV1(cas,digest),{throwIfNoEntry:false})??statSync(casPackedPathV1(casObjectPathV1(cas,digest)))).size,0);
  for(const [index,unit] of units.entries())expect(enqueueUploadV1(root,job({key:String(index+4).repeat(64),localKey:unit.localKey,cwd:unit.out,queuedMs:unit.queuedMs,claimed:false}))).toBe(true);
  const environment={SEMIO_REMOTE_CACHE_ENDPOINT:`http://127.0.0.1:${proxy.port}`,SEMIO_REMOTE_CACHE_INSTANCE:"main",SEMIO_REMOTE_CACHE_ACCESS:"read-write",SEMIO_REMOTE_CACHE_TOKEN:"w-token",SEMIO_CAS_ROOT:cas};
  const drained=drainUploadsV1(root,environment,{idleMilliseconds:0,pinMaximumBytes:bytes([...units[0]!.digests,...units[1]!.digests])+spare});
  for(let tries=0;tries<200&&!units[0]!.digests.every(digest=>pins(cas).has(digest));tries++)await Bun.sleep(25);
  const held=units.map(unit=>unit.digests.filter(digest=>!units[0]!.digests.includes(digest)||unit===units[0]).every(digest=>pins(cas).has(digest)));
  open();await drained;
  expect(held,`with ${spare} bytes to spare`).toEqual([true,spare===0,false]);
 }
},120000);

test("one stalled upload does not stall the others'''
edit(test,'test("one stalled upload does not stall the others',case)
if sys.argv[1:]!=['test']:
    edit(u,'bytes:statSync(casObjectPathV1(cas,sha256),{throwIfNoEntry:false})?.size??0}));','bytes:(statSync(casObjectPathV1(cas,sha256),{throwIfNoEntry:false})??statSync(casPackedPathV1(casObjectPathV1(cas,sha256)),{throwIfNoEntry:false}))?.size??0}));')
    edit(u,'import {planSpoolPinV1,type PinJobV1} from "../📌️pin-plan/🟦️.ts";\n','import {planSpoolPinV1,type PinJobV1} from "../📌️pin-plan/🟦️.ts";\nimport {casPackedPathV1} from "../../../../../🏗️build/🗄️cas/🗜️packed/🟦️.ts";\n')
print('patched')
