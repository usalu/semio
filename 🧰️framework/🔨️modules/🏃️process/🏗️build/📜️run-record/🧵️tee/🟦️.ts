import{openSync,readFileSync,writeSync}from"node:fs";
import{join}from"node:path";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};

const P=schema.definitions.Policy.const;
export type RunTeeStreamV1={write(chunk:string|Uint8Array,...rest:unknown[]):boolean};
const copies=new WeakMap<RunTeeStreamV1,(chunk:string|Uint8Array,rest:readonly unknown[])=>void>();
/** 📋️ Copies a direct writer's bytes into its owning run log without writing to the stream twice. */
export function copyOwnedRunOutputV1(stream:RunTeeStreamV1,chunk:string|Uint8Array):void{copies.get(stream)?.(chunk,[]);}


/** 🧵️ Copies everything this process writes to its standard output and error into the output log of its run, in the process itself (no extra process, no pipe, so a terminal stays a terminal): the streams keep their own write and the copy is one synchronous append per chunk, stopped with one marker line at `maximumOutputBytes`. Only the process the launcher opened the run for tees (the pid of the record is its own pid and the record is still running), so a child that inherits the variables never copies into its parent's log. Install it before anything else binds the streams (the machine-output contract binds them when it is imported), then the result stream is copied too. What a child process writes straight to the inherited descriptors does not pass through here. Answers whether the tee is on.
 * @see ./🧪️tests/🟦️.ts */
export function teeRunOutputV1(environment:Readonly<Record<string,string|undefined>>,streams:Readonly<{stdout:RunTeeStreamV1;stderr:RunTeeStreamV1}>=process as unknown as Readonly<{stdout:RunTeeStreamV1;stderr:RunTeeStreamV1}>,options:Readonly<{pid?:number;maximumBytes?:number}>={}):boolean{
 const directory=environment[P.environmentDirectory];
 if(directory===undefined||directory==="")return false;
 let fd:number;
 try{
  const record=JSON.parse(readFileSync(join(directory,P.recordFile),"utf8")) as{pid?:unknown;state?:unknown};
  if(record.pid!==(options.pid??process.pid)||record.state!=="running")return false;
  fd=openSync(join(directory,P.outputFile),"a");
 }catch{return false;}
 const limit=options.maximumBytes??P.maximumOutputBytes;
 let written=0,full=false;
 const copy=(chunk:string|Uint8Array,rest:readonly unknown[]):void=>{
  if(full)return;
  try{
   const bytes=typeof chunk==="string"?Buffer.from(chunk,typeof rest[0]==="string"?rest[0] as BufferEncoding:"utf8"):chunk;
   if(written+bytes.length>limit){full=true;writeSync(fd,P.truncatedLine);return;}
   writeSync(fd,bytes);written+=bytes.length;
  }catch{full=true;}
 };
 for(const stream of[streams.stdout,streams.stderr]){
  copies.set(stream,copy);
  const original=stream.write.bind(stream);
  stream.write=(chunk:string|Uint8Array,...rest:unknown[]):boolean=>{copy(chunk,rest);return original(chunk,...rest);};
 }
 return true;
}
