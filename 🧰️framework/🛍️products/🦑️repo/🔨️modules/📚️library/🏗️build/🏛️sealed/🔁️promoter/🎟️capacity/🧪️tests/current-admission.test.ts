import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{withSealedPromotionCapacityV1}from"../🟦️.ts";
import{publicationPhasedV1}from"../../../🟦️.ts";
import{entrySessionV1}from"../../../🚦️trampoline/🧲️group/🟦️.ts";
import{createNxAuthorizerReadSessionV1}from"../../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🔒️read-session/🟦️.ts";
import cases from"./current-admission.json"with{type:"json"};

test("current captures choose upfront admission before a segmented session is selected",async()=>{
 const db=new Database(":memory:");try{for(const row of cases){const expected=db.query("SELECT NOT ? AS phased").get(row.current) as {phased:number};expect(Boolean(expected.phased),row.name).toBe(row.phased);expect(publicationPhasedV1(row.current),row.name).toBe(row.phased);}}finally{db.close();}
 const events:string[]=[],rules={degradeAfterMilliseconds:20,deferAfterMilliseconds:200,deferMaximumMilliseconds:300,progressWindowMilliseconds:50,progressSpareMegabytes:1},size={megabytes:2048,segmentMegabytes:1024,capMegabytes:2048,basis:"flat" as const};
 await withSealedPromotionCapacityV1({},()=>{},undefined,async(_env,_signal,due)=>{const shared=createNxAuthorizerReadSessionV1(),entry=entrySessionV1(shared,due);expect(due.mode()).toBe("segmented");expect(entry.session).not.toBe(shared);entry.session.directories.set("x",Promise.resolve({device:1n,inode:1n}));entry.release();expect(entry.session.directories.size).toBe(0);events.push("captured");},{phased:publicationPhasedV1(true),rules:rules as never,size:()=>size,read:()=>undefined,reserve:((input:{megabytes:number;signal:AbortSignal})=>{events.push("reserve:"+input.megabytes);return{granted:input.megabytes===1024?Promise.resolve({megabytes:1024,environment:{SEMIO_HOST_CAPACITY_GRANT:"test"}}):new Promise((_resolve,reject)=>input.signal.addEventListener("abort",()=>reject(input.signal.reason),{once:true})),release:()=>events.push("release:"+input.megabytes),ended:async()=>{}};}) as never});
 expect(events).toEqual(["reserve:2048","release:2048","reserve:1024","captured","release:1024"]);
});
