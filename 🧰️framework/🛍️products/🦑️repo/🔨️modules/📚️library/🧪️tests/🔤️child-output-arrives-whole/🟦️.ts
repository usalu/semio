/** 🔤️ Text from child programs and sockets arrives whole: each converted place, through its own entry, gets an emoji path in two pieces with a pause inside a character. */
import {describe,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createServer} from "node:net";
import {join} from "node:path";
import {PassThrough} from "node:stream";
import {finished} from "node:stream/promises";
import {testPythonV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {onStreamTextV1} from "../../../../../../🔨️modules/🏃️process/📥️capture/🔤️stream-text/🟦️.ts";
import {captureArtifactContract} from "../../⚡️caching/📦️artifacts/🏃️contract-capture/🟦️.ts";
import {awaitsAdmissionV1} from "../../⚡️caching/🦀️cargo/🗃️unit-cache/🛰️broker/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts";
import {halves,PAUSE,scratch,writes} from "./🎭️pieces/🟦️.ts";
import schema from "./🧬️schema.json" with {type:"json"};
import vectors from "./🔣️.json" with {type:"json"};

const path=vectors.lines[0]!,whole=Buffer.from(vectors.lines.map(line=>line+"\n").join(""));

const read=async(pieces:readonly Buffer[]):Promise<string>=>{
 const stream=new PassThrough();let text="";
 onStreamTextV1(stream,part=>{text+=part;});
 for(const piece of pieces)stream.write(piece);
 stream.end();await finished(stream);
 return text;
};

describe("every cut of a text of emoji paths",()=>{
 test("the vectors obey their schema",()=>{
  expect(validateJsonSchemaSubset(schema.definitions.Vectors,vectors,schema)).toEqual([]);
 });

 test("every byte position, byte by byte and a cut ending read as the Python incremental decoder reads them, lines whole",async()=>{
  const ran=spawnSync(testPythonV1()!,["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
  expect(ran.status,ran.stderr).toBe(0);
  const oracle=JSON.parse(ran.stdout) as{cuts:string[][];single:string[];broken:string[]},expected=[...vectors.lines,""];
  expect(oracle.cuts.length).toBe(whole.length+1);
  for(let at=0;at<=whole.length;at++){
   const lines=(await read([whole.subarray(0,at),whole.subarray(at)])).split("\n");
   expect(lines,"cut "+at).toEqual(expected);expect(lines,"cut "+at).toEqual(oracle.cuts[at]!);
  }
  const single=(await read([...whole].map(byte=>Buffer.from([byte])))).split("\n");
  expect(single).toEqual(expected);expect(single).toEqual(oracle.single);
  for(const[index,row]of vectors.brokenEndings.entries()){
   const text=await read([whole,Buffer.from(row.bytes,"hex")]);
   expect(text,row.name).toBe(whole.toString("utf8")+"\uFFFD");expect(text,row.name).toBe(oracle.broken[index]!);
  }
 });
});

describe("each converted place",()=>{
 test("contract capture: both outputs arrive whole",async()=>{
  await scratch(async folder=>{
   expect(await captureArtifactContract(process.execPath,["-e",writes(halves(path))],folder,30_000)).toBe(path);
   const failure=await captureArtifactContract(process.execPath,["-e",writes(halves(path),"stderr",1)],folder,30_000).then(()=>"",error=>String((error as Error).message));
   expect(failure).toContain(path);
  });
 });

 test("cache broker: the row read from the socket is the row the broker sent",async()=>{
  await scratch(async folder=>{
   const endpoint=process.platform==="win32"?"\\\\.\\pipe\\whole-"+process.pid:join(folder,"b"),line=JSON.stringify({v:1,op:"queued",waiting:true,lane:path});
   const server=createServer(socket=>{socket.once("data",async()=>{for(const piece of halves(line+"\n")){socket.write(Buffer.from(piece,"hex"));await new Promise(done=>setTimeout(done,PAUSE));}socket.end();});socket.on("error",()=>{});});
   await new Promise<void>(done=>server.listen(endpoint,done));
   const parse=JSON.parse,parsed:string[]=[];
   JSON.parse=((text:string,reviver?:(key:string,value:unknown)=>unknown)=>{parsed.push(text);return parse(text,reviver);}) as typeof JSON.parse;
   try{expect(await awaitsAdmissionV1({[UNIT_CACHE_POLICY_V1.broker.environment]:endpoint,[UNIT_CACHE_POLICY_V1.broker.pass]:"pass"},[process.pid])).toBe(true);}
   finally{JSON.parse=parse;server.close();}
   expect(parsed).toContain(line);
  });
 });
});
