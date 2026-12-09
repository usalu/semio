import{mkdirSync,readFileSync,renameSync,rmSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import policy from"./🔣️.json"with{type:"json"};

/** 🩹️ What a worker wrote down when its gate work was refused for its own implementation or launcher: when and the text of the refusal, as the worker answered it. */
export type LauncherRefusalV1=Readonly<{atMs:number;message:string}>;

/** 📍️ The file of the refusal record of the checkout at `root`, next to the other machine-local facts of the fleet (`.cache/f`). */
export const launcherRefusalFileV1=(root:string):string=>join(root,...policy.directory,policy.file);

/** 💾️ Writes the refusal of this worker atomically (temporary name, then rename); never throws, a record that cannot be written costs only the early signal to the readiness loop. The message is kept at its last `maximumMessageCharacters`, where the cause stands.
 * @see ./🔣️.json */
export function writeLauncherRefusalV1(root:string,message:string,nowMs:number=Date.now()):void{
 const path=launcherRefusalFileV1(root),temporary=`${path}.${process.pid}.tmp`;
 try{mkdirSync(join(root,...policy.directory),{recursive:true});writeFileSync(temporary,JSON.stringify({version:1,atMs:nowMs,message:message.slice(-policy.maximumMessageCharacters)}));renameSync(temporary,path);}
 catch{try{rmSync(temporary,{force:true});}catch{}}
}

/** 📖️ Reads the refusal record: `null` when there is none, it is malformed or older than `maximumAgeSeconds` (an old refusal describes a launcher nobody waits for any more). */
export function readLauncherRefusalV1(root:string,nowMs:number=Date.now()):LauncherRefusalV1|null{
 try{
  const row=JSON.parse(readFileSync(launcherRefusalFileV1(root),"utf8")) as Partial<{version:number;atMs:number;message:string}>;
  if(row.version!==1||typeof row.atMs!=="number"||typeof row.message!=="string"||nowMs-row.atMs>policy.maximumAgeSeconds*1000)return null;
  return{atMs:row.atMs,message:row.message};
 }catch{return null;}
}
