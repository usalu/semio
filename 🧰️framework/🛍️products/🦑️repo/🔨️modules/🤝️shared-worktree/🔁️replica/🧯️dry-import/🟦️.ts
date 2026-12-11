import {spawn} from "node:child_process";
import {join} from "node:path";
import {pathToFileURL} from "node:url";

/** 🧯️ Where the entry of the replica code lies below a worktree: the file the boot stage runs as the daemon, so the file whose import decides whether a code swap or restart may happen. */
export const SUPERVISOR_ENTRY_RELATIVE_V1:readonly string[]=["🧰️framework","🛍️products","🦑️repo","🔨️modules","🤝️shared-worktree","🔁️replica","🛟️supervisor","🟦️.ts"];

/** 🧯️ Imports `file` in a child process of this runtime and answers why it failed (a missing export, a syntax error, a missing file, no answer in time), `undefined` when every import resolves: nothing of the file runs but its module body. The decision point of a code swap or restart: a refusal keeps the running daemon.
 * @see ../🥾️entry/🟨️.mjs `dryImportV1` (the boot stage keeps its own copy: it has no import of the replica) */
export function dryImportRefusalV1(file:string,options:Readonly<{timeoutMilliseconds?:number;runtime?:string}>={}):Promise<string|undefined>{
 return new Promise(done=>{
  const code=`import(${JSON.stringify(pathToFileURL(file).href)}).then(()=>process.exit(0),error=>{console.error(String(error?.message??error).split("\\n")[0]);process.exit(1);})`;
  let text="",finished=false;
  const finish=(reason:string|undefined)=>{if(finished)return;finished=true;clearTimeout(timer);done(reason);};
  const child=spawn(options.runtime??process.execPath,["-e",code],{stdio:["ignore","ignore","pipe"]});
  const timer=setTimeout(()=>{child.kill("SIGKILL");finish("the import did not finish in time");},options.timeoutMilliseconds??30_000);
  child.stderr?.on("data",chunk=>{if(text.length<400)text+=String(chunk);});
  child.on("error",error=>finish(error.message));
  child.on("close",status=>finish(status===0?undefined:text.trim().split("\n")[0]||`the import ended with ${status}`));
 });
}

/** 🧯️ The named finding of a refused swap, in both languages. */
export function swapRefusedMessageV1(reason:string):string{
 return `The worktree code does not import (${reason}): the swap is refused and the running daemon stays / Der Code des Arbeitsverzeichnisses lässt sich nicht importieren (${reason}): der Wechsel wird verweigert und der laufende Daemon bleibt`;
}

/** 🧯️ The entry of the replica code of `worktree`. */
export const supervisorEntryOfV1=(worktree:string):string=>join(worktree,...SUPERVISOR_ENTRY_RELATIVE_V1);
