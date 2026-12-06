/** 📊️ Law: the counters of the adopt and poll path count every outcome once, equal an independent Python model over 200 seeded event sequences, print one line in English and German that names every number, and the hot names are read from the store once per interval and counted as listed.
 * @see ../../🟨️.mjs `createAdoptCountersV1` `createHotNamesV1` */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{join}from"node:path";
import{TAKE_POLICY_V1,createAdoptCountersV1,createHotNamesV1,recordTakeLookFailureV1}from"../../🟨️.mjs";
import schema from"../../🧬️schema/🔣️.json"with{type:"json"};

const seeded=(seed:number)=>()=>{seed|=0;seed=seed+0x6D2B79F5|0;let t=Math.imul(seed^seed>>>15,1|seed);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296;};
const outcomes=["fetched","present","stale","incomplete","miss","fault","bogus"],lanes=["adopt","infer","pass","poll"] as const,kinds=["file","closure","analysis","readdirNames","exists",undefined,""];

test("200 seeded event sequences: the counters equal the independent Python model",()=>{
 const python=Bun.which("python3")??"python3",oracle=join(import.meta.dir,"🐍️.py");
 for(let seed=1;seed<=200;seed++){
  const next=seeded(seed),pick=<T,>(list:readonly T[])=>list[Math.floor(next()*list.length)]!,counters=createAdoptCountersV1(),events:any[]=[];
  for(let step=0;step<60;step++){
   const kind=pick(["list","look","outcome","staleRow","skip","gate","inferredListed"]);
   if(kind==="list"){const names=Array.from({length:Math.floor(next()*5)},()=>"o"+Math.floor(next()*20));counters.list(names);events.push({k:kind,names});}
   else if(kind==="look"){const lane=pick(lanes);counters.look(lane);events.push({k:kind,lane});}
   else if(kind==="outcome"){const o=pick(outcomes);counters.outcome(o);events.push({k:kind,o});}
   else if(kind==="staleRow"){const row=pick(kinds);counters.staleRow(row);events.push({k:kind,kind:row??null});}
   else if(kind==="skip"){const name="o"+Math.floor(next()*20);counters.skipInferring(name);events.push({k:kind,name});}
   else if(kind==="gate"){const ms=Math.floor(next()*3000);counters.gateWait(ms);events.push({k:kind,ms});}
   else{counters.inferredListed();events.push({k:kind});}
  }
  const run=spawnSync(python,["-I",oracle],{input:JSON.stringify({events}),encoding:"utf8"});
  expect(run.status,run.stderr).toBe(0);
  expect(JSON.parse(JSON.stringify(counters.counts())),"seed "+seed).toEqual(JSON.parse(run.stdout));
  const expected=JSON.parse(run.stdout),summary=counters.summary();expect(summary).toEqual(Object.fromEntries(Object.keys(summary).map(key=>[key,expected[key]])));
 }
});

test("the line names every number in English and in German and the two texts take the same fields",()=>{
 const counters=createAdoptCountersV1();
 counters.list(["a","b","c"]);counters.look("adopt");counters.look("infer");counters.look("pass");counters.outcome("fetched");counters.outcome("present");counters.outcome("stale");counters.staleRow("file");counters.staleRow("file");counters.staleRow("closure");counters.outcome("incomplete");counters.outcome("miss");counters.outcome("fault");counters.skipInferring("a");counters.gateWait(2600);counters.inferredListed();
 const en=counters.line("en"),de=counters.line("de");
 expect(en).toBe("adoption: 3 owners listed as stored in the fleet, 3 looks (1 by the adopt loop, 1 before a local inference, 1 by the pass), 2 adopted (1 fetched, 1 present), 1 stale (closure 1, file 2), 1 incomplete, 1 missed, 1 faulted (unknown 1), 0 cancelled; set aside: 1 listed owners already inferring here, 1 waits of looks at the memory gate (3 s), 1 owners inferred here although the fleet lists them");
 expect(de).toContain("3 Projekte von der Flotte als gespeichert gemeldet");expect(de).toContain("(closure 1, file 2)");expect(de).toContain("(3 s)");
 const fields=(text:string)=>[...text.matchAll(/\{(\w+)\}/gu)].map(match=>match[1]!).sort();
 const texts=schema.definitions.Texts.const;expect(fields(texts.de.adopt)).toEqual(fields(texts.en.adopt));
 expect(en).not.toContain("{");expect(de).not.toContain("{");
 expect(createAdoptCountersV1().line("en")).toContain("0 owners listed");
});

test("unrecognized lookup fault reasons use the bounded unknown counter, every other failure is typed, and cancellation stays separate",()=>{
 const counters=createAdoptCountersV1(),failure={code:"BUILD_TAKE_MISS",outcome:"fault",lookupFault:"https://example.invalid/private-owner"};
 expect(recordTakeLookFailureV1(failure,counters,false)).toBe("fault");
 expect(recordTakeLookFailureV1(Error("broken probe"),counters,false)).toBe("miss");
 expect(recordTakeLookFailureV1(failure,counters,true)).toBe("miss");
 expect(recordTakeLookFailureV1({code:"BUILD_TAKE_MISS",outcome:"miss"},counters,false)).toBe("miss");
 expect(recordTakeLookFailureV1({code:"BUILD_TAKE_MISS",outcome:"fetched"},counters,false)).toBe("stale");
 expect(counters.counts()).toMatchObject({fault:2,miss:1,stale:1});
 expect(counters.lookups()).toEqual({misses:1,cancelled:1,faults:{...zeroFaults(),unknown:1,other:1}});
 expect(counters.line("en")).not.toContain("private-owner");
});

const zeroFaults=()=>Object.fromEntries(schema.definitions.LookupFaultCounts.required.map(key=>[key,0]));
const raised=(code:string|undefined,message:string,extra:object={})=>Object.assign(Error(message),code===undefined?{}:{code},extra);

test("a farm job that failed is counted as farm-job and names its owner",()=>{
 const counters=createAdoptCountersV1();
 expect(recordTakeLookFailureV1(raised("graph.farm-job-failed","farm refused the look"),counters,false,"@semio-tech/a")).toBe("miss");
 expect(counters.lookups().faults).toEqual({...zeroFaults(),"farm-job":1});
 expect(counters.faulted()).toEqual({total:1,first:[{owner:"@semio-tech/a",reason:"farm-job"}]});
});

test("a deferred owner is counted as owner-deferred",()=>{
 const counters=createAdoptCountersV1();
 recordTakeLookFailureV1(raised("BUILD_OWNER_DEFERRED","deferred"),counters,false,"b");
 expect(counters.lookups().faults).toEqual({...zeroFaults(),"owner-deferred":1});
 expect(counters.faulted().first).toEqual([{owner:"b",reason:"owner-deferred"}]);
});

test("a store that changed is counted as store-changed by its code and by its flag",()=>{
 const counters=createAdoptCountersV1();
 recordTakeLookFailureV1(raised("BUILD_STORE_CHANGED","moved"),counters,false,"c");
 recordTakeLookFailureV1(raised(undefined,"moved",{storeChanged:true}),counters,false,"d");
 expect(counters.lookups().faults).toEqual({...zeroFaults(),"store-changed":2});
 expect(counters.faulted().first.map(row=>row.owner)).toEqual(["c","d"]);
});

test("an unknown throw keeps its code and the head of its message and counts as other",()=>{
 const counters=createAdoptCountersV1(),long="x".repeat(500)+"\nsecond line";
 expect(recordTakeLookFailureV1(raised("ECONNRESET","socket hung up\nat somewhere"),counters,false,"e")).toBe("miss");
 recordTakeLookFailureV1(raised(undefined,long),counters,false,"f");
 recordTakeLookFailureV1("a string was thrown",counters,false,"g");
 recordTakeLookFailureV1({code:"BUILD_TAKE_MISS",outcome:"fault"},counters,false,"h");
 expect(counters.lookups().faults).toEqual({...zeroFaults(),other:4});
 const {first}=counters.faulted();
 expect(first[0]).toEqual({owner:"e",reason:"other",code:"ECONNRESET",message:"socket hung up at somewhere"});
 expect(first[1]!.code).toBe("Error");expect(first[1]!.message!.length).toBeLessThanOrEqual(schema.definitions.Policy.const.faultMessageCharacters);
 expect(first[2]).toEqual({owner:"g",reason:"other",code:"string",message:"a string was thrown"});
 expect(first[3]).toEqual({owner:"h",reason:"other",code:"BUILD_TAKE_MISS",message:""});
 expect(counters.line("en")).toContain("e (other ECONNRESET: socket hung up at somewhere)");
});

test("a typed fleet lookup fault keeps its reason and names its owner",()=>{
 const counters=createAdoptCountersV1();
 recordTakeLookFailureV1({code:"BUILD_TAKE_MISS",outcome:"fault",lookupFault:"transport"},counters,false,"i");
 expect(counters.lookups().faults).toEqual({...zeroFaults(),transport:1});
 expect(counters.faulted().first).toEqual([{owner:"i",reason:"transport"}]);
});

test("the faulted owners are named once each, the first 20 only, in the adoption line in both languages",()=>{
 const counters=createAdoptCountersV1(),limit=schema.definitions.Policy.const.faultedOwnersMaximum;
 expect(limit).toBe(20);
 for(let owner=0;owner<25;owner++){const name="o"+owner;recordTakeLookFailureV1(raised("graph.farm-job-failed","x"),counters,false,name);recordTakeLookFailureV1(raised("graph.farm-job-failed","x"),counters,false,name);}
 const {total,first}=counters.faulted();
 expect(total).toBe(25);expect(first.length).toBe(20);expect(first[0]!.owner).toBe("o0");expect(first[19]!.owner).toBe("o19");
 expect(counters.lookups().faults["farm-job"]).toBe(50);
 const en=counters.line("en"),de=counters.line("de");
 expect(en).toContain("50 faulted (farm-job 50); first 20 of 25 faulted owners: o0 (farm-job), o1 (farm-job)");
 expect(en).not.toContain("o20 (");
 expect(de).toContain("die ersten 20 von 25 gestörten Projekten: o0 (farm-job)");
 expect(en).not.toContain("{");expect(de).not.toContain("{");
});

test("the hot names are scanned in the background once per interval after the last scan ended, an ask never waits, and every name counts as listed once",async()=>{
 let time=1000,reads=0,open:((names:Set<string>)=>void)|undefined;const counters=createAdoptCountersV1(),names=[["a","b"],["b","c"],["d"]];
 const hot=createHotNamesV1({read:()=>new Promise<Set<string>>(resolve=>{const list=names[Math.min(reads++,2)]!;open=()=>resolve(new Set(list));}),counters,now:()=>time,policy:{...TAKE_POLICY_V1,hotNamesMilliseconds:10000}});
 await Promise.resolve();expect(reads).toBe(1);expect([...hot()]).toEqual([]);
 time+=60000;for(let call=0;call<1000;call++)hot();expect(reads).toBe(1);
 open!(new Set());await hot.settled();expect([...hot()].sort()).toEqual(["a","b"]);expect(reads).toBe(1);
 time+=9999;expect([...hot()].sort()).toEqual(["a","b"]);expect(reads).toBe(1);
 time+=1;hot();await Promise.resolve();expect(reads).toBe(2);expect([...hot()].sort()).toEqual(["a","b"]);
 open!(new Set());await hot.settled();expect([...hot()].sort()).toEqual(["b","c"]);
 time+=10000;hot();await Promise.resolve();open!(new Set());await hot.settled();expect(counters.counts().listed).toBe(4);
 for(let call=0;call<1000;call++)hot();expect(reads).toBe(3);
});

test("a failed scan keeps the names known and the next scan waits its interval",async()=>{
 let time=0,reads=0;const hot=createHotNamesV1({read:async()=>{reads++;if(reads===2)throw Error("store unreadable");return new Set(["x"+reads]);},now:()=>time,policy:{...TAKE_POLICY_V1,hotNamesMilliseconds:1000}});
 await hot.settled();expect([...hot()]).toEqual(["x1"]);
 time+=1000;hot();await hot.settled();expect([...hot()]).toEqual(["x1"]);expect(reads).toBe(2);
 time+=999;hot();await hot.settled();expect(reads).toBe(2);
 time+=1;hot();await hot.settled();expect([...hot()]).toEqual(["x3"]);
});
