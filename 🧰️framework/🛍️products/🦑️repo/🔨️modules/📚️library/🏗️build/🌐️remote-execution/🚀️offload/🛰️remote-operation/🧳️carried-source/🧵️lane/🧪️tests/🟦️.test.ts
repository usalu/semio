/** 🚮️ Contract: every new lane of a carried job goes once the job ended, its receipts first, and one that has to stay keeps no other; every other lane stays, one that somebody else took since included, and every refusal is named, as are the lanes of before the job. The announcements, listings, takings and endings equal the independent Python oracle. */
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{expect,test}from"bun:test";
import native from"../../../../../../../🏃️process/🦀️cargo/🛤️native/🧬️schema/🔣️.json"with{type:"json"};
import{tryClaimV1}from"../../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🔒️lock/🟦️.ts";
import{holdLaneV1,lanePathsV1}from"../../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";
import{carriedLaneOverV1,trimWorkerLanesV1}from"../../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧹️idle-trim/🟦️.ts";
import{carriedLanesAnnouncedV1,watchCarriedLaneV1}from"../🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import trim from"../../../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧹️idle-trim/🧬️schema/🔣️.json"with{type:"json"};
import{leftLaneV1}from"./🧱️left-lane/🟦️.ts";
import vectors from"./🔣️.json"with{type:"json"};

const sentence=(lane:string,choice:string)=>native.definitions.Messages.const.en.lane.replace("{lane}",lane).replace("{choice}",choice).replace("{live}","1").replace("{maximum}","32")+"\n";

test("announcements, listings, takings and endings equal the independent oracle",()=>{
 expect(spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py")]).status).toBe(0);
 expect(Object.keys(schema.messages.de).sort()).toEqual(Object.keys(schema.messages.en).sort());expect(Object.keys(schema.listings.de).sort()).toEqual(Object.keys(schema.listings.en).sort());
 for(const row of vectors.announcements){
  expect([...carriedLanesAnnouncedV1(row.chunks.join(""))].sort()).toEqual([...row.lanes].sort());
  const notes:string[]=[],watch=watchCarriedLaneV1({checkout:"/nonexistent",units:"/nonexistent/u",note:line=>notes.push(line)});
  for(const chunk of row.chunks)watch.push(chunk);
  const end=watch.end();
  expect(end.outcomes.map(outcome=>outcome.kind)).toEqual(row.lanes.length===0?["none"]:row.lanes.map(lane=>lane.includes("/")?"form":"gone"));
  expect(watch.end()).toBe(end);expect(notes).toEqual([end.text]);
 }
},60000);

for(const row of vectors.listings)test(`listing: ${row.name}`,()=>{
 const store=realpathSync(mkdtempSync(join(tmpdir(),"semio-carried-lane-"))),units=join(store,"u"),lanes=join(units,"l");
 const lay=(names:readonly string[]|null)=>{rmSync(lanes,{recursive:true,force:true});mkdirSync(units,{recursive:true});if(names===null)writeFileSync(lanes,"");else for(const name of["",...names])mkdirSync(join(lanes,name),{recursive:true});};
 try{
  lay(row.before);
  const watch=watchCarriedLaneV1({checkout:store,units,note:()=>{}});
  lay(row.after);
  const end=watch.end();
  expect(end.outcomes).toEqual([{kind:"none"}]);expect(end.stays).toBe(true);
  expect(end.text.split("\n").slice(1)).toEqual((["stood","vanished"]as const).flatMap(kind=>row[kind]===null?[]:[(["en","de"]as const).map(language=>schema.listings[language][kind].replace("{lanes}",row[kind]!)).join(" / ")]));
  expect(end.text).not.toContain(store);
 }finally{rmSync(store,{recursive:true,force:true});}
},60000);

type Taking=(typeof vectors.takings)[number];
function taking(row:Taking){
 const store=realpathSync(mkdtempSync(join(tmpdir(),"semio-carried-lane-"))),id="p0a1b2",units=join(store,"u"),paths=lanePathsV1(units,id),mark=join(paths.base,trim.carriedMark);
 const record=(fields:object|null)=>{if(fields===null)writeFileSync(paths.metadata,"");else writeFileSync(paths.metadata,JSON.stringify({version:1,id,...fields}));};
 const watch=watchCarriedLaneV1({checkout:store,units,note:()=>{}}),lane=leftLaneV1(store,id);lane.release();
 record(row.announced);watch.push(sentence(id,"new"));
 if(row.namedAgain!==null){record(row.namedAgain);watch.push(sentence(id,"warm"));}
 record(row.atEnd);
 return{store,units,id,mark,watch,lane};
}

for(const row of vectors.takings)test(`taking: ${row.name}`,()=>{
 const{store,units,id,mark,watch,lane}=taking(row);
 try{
  if(row.mark==="none")rmSync(mark,{force:true});
  if(row.mark==="other")writeFileSync(mark,JSON.stringify({...JSON.parse(readFileSync(mark,"utf8")),job:"another"}));
  const other=row.mark==="other"?readFileSync(mark,"utf8"):undefined,end=watch.end(),stays=row.kind!=="removed";
  expect(end.outcomes).toEqual([{kind:row.kind as keyof typeof schema.messages.en,lane:id}]);expect(end.stays).toBe(stays);expect(lane.exists()).toBe(stays);
  for(const language of["en","de"]as const)expect(end.text).toContain(schema.messages[language][row.kind as keyof typeof schema.messages.en].replace("{lane}",id));
  if(other!==undefined)expect(readFileSync(mark,"utf8")).toBe(other);else expect(existsSync(mark)).toBe(false);
  expect(carriedLaneOverV1(units,id)).toBe(false);
 }finally{rmSync(store,{recursive:true,force:true});}
},60000);

for(const row of vectors.takings)if(row.maintenance!==null)test(`maintenance after a worker that is gone: ${row.name}`,async()=>{
 const{store,units,mark,lane}=taking(row);
 try{
  if(existsSync(mark))writeFileSync(mark,JSON.stringify({...JSON.parse(readFileSync(mark,"utf8")),startMs:1}));
  const done=await trimWorkerLanesV1("/unused",undefined,{units,quotaBytes:1e12,say:()=>{}});
  expect(done.removed.map(removed=>removed.reason)).toEqual(row.maintenance?["carried"]:[]);expect(lane.exists()).toBe(!row.maintenance);expect(existsSync(mark)).toBe(false);
 }finally{rmSync(store,{recursive:true,force:true});}
},60000);

for(const row of vectors.endings)test(`ending: ${row.name}`,()=>{
 const blocks=row.blocks as Readonly<Record<string,string|undefined>>,store=realpathSync(mkdtempSync(join(tmpdir(),"semio-carried-lane-"))),other=leftLaneV1(store,"other");other.release();
 const watch=watchCarriedLaneV1({checkout:store,units:other.units,note:()=>{}}),own=leftLaneV1(store,"own"),second=leftLaneV1(store,"second"),lanes={own,second,other},ends:(()=>void)[]=[];
 for(const lane of[own,second]){
  const block=blocks[lane.id];
  if(block==="live")ends.push(lane.release);else lane.release();
  if(block==="claimed"){const claim=tryClaimV1(join(lane.units,"k"),"lane-"+lane.id)!;ends.push(()=>claim.release());}
  if(block==="held")expect(holdLaneV1(lane.units,lane.id,Date.now())).toBe(true);
  if(block==="conflict"){mkdirSync(dirname(lane.receipt),{recursive:true});writeFileSync(lane.receipt,"first writer");}
 }
 try{
  for(const[lane,choice]of row.announced as[string,string][])watch.push(sentence(lane,choice));
  const end=watch.end();
  expect(end.outcomes.map(outcome=>outcome.kind as string)).toEqual(row.kinds);expect(end.stays).toBe(row.kinds.some(kind=>kind!=="removed"&&kind!=="gone"));
  expect(Object.entries(lanes).filter(([,lane])=>lane.exists()).map(([name])=>name).sort()).toEqual(row.left);
  for(const outcome of end.outcomes){
   for(const language of["en","de"]as const)expect(end.text).toContain(schema.messages[language][outcome.kind].replace("{lane}",outcome.lane??""));
   if(outcome.kind==="removed")expect(readFileSync(lanes[outcome.lane as"own"|"second"].receipt,"utf8")).toBe(outcome.lane!);
   if(outcome.kind==="conflict")expect(readFileSync(lanes[outcome.lane as"own"|"second"].receipt,"utf8")).toBe("first writer");
   if(["claimed","held","live","conflict"].includes(outcome.kind))expect(carriedLaneOverV1(own.units,outcome.lane!)).toBe(true);
  }
  expect(existsSync(other.receipt)).toBe(false);expect(carriedLaneOverV1(own.units,"other")).toBe(false);
 }finally{for(const end of ends)end();rmSync(store,{recursive:true,force:true});}
},60000);

test("a product lane a job announces is never marked for the maintenance",()=>{
 const store=realpathSync(mkdtempSync(join(tmpdir(),"semio-carried-lane-")));
 try{
  mkdirSync(join(store,"u"),{recursive:true});
  const watch=watchCarriedLaneV1({checkout:store,units:join(store,"u"),note:()=>{}}),product=leftLaneV1(store,"qabc");product.release();
  watch.push(sentence("qabc","new"));
  expect(watch.end().outcomes).toEqual([{kind:"form",lane:"qabc"}]);expect(product.exists()).toBe(true);expect(carriedLaneOverV1(product.units,"qabc")).toBe(false);
 }finally{rmSync(store,{recursive:true,force:true});}
},60000);
