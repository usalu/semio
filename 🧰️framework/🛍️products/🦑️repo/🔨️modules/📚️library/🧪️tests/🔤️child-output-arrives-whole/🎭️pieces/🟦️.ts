/** 🎭️ The means of the tests that send a text in two pieces through a real child: the cut, the writing program and the stand-ins for system programs.
 * @see ../🟦️.ts */
import {expect} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {delimiter,join} from "node:path";
import {pathToFileURL} from "node:url";

/** ⏸️ The pause between two pieces, long enough that each arrives as a chunk of its own. */
export const PAUSE=60;
/** ✂️ The two pieces of a text, cut in the middle of its first four byte character. */
export const halves=(text:string):string[]=>{const bytes=Buffer.from(text),at=bytes.findIndex(byte=>byte>=0xf0)+2;expect(at).toBeGreaterThan(1);return[bytes.subarray(0,at).toString("hex"),bytes.subarray(at).toString("hex")];};
/** ✍️ A program that writes the pieces to one of its outputs with a pause between them, then ends with the status. */
export const writes=(pieces:readonly string[],output:"stdout"|"stderr"="stdout",status=0):string=>`for(const piece of ${JSON.stringify(pieces)}){process.${output}.write(Buffer.from(piece,"hex"));await new Promise(done=>setTimeout(done,${PAUSE}));}process.exitCode=${status};`;
export const scratch=async<T>(run:(folder:string)=>Promise<T>):Promise<T>=>{const folder=mkdtempSync(join(tmpdir(),"whole-"));try{return await run(folder);}finally{rmSync(folder,{recursive:true,force:true});}};
/** 🎭️ A stand-in for a system program, under its name in the folder. */
export const standIn=(folder:string,name:string,program:string):string=>{
 const script=join(folder,name+".mjs"),file=join(folder,name);
 writeFileSync(script,program);writeFileSync(file,`#!/bin/sh\nexec '${process.execPath}' '${script}'\n`);chmodSync(file,0o755);
 return file;
};
/** 🚪️ Calls an entry of a module, named by its absolute path, in a process whose search path finds the stand-in first, and answers its result. */
export const throughStandIn=(folder:string,module:string,call:string):unknown=>{
 const program=`const m=await import(${JSON.stringify(pathToFileURL(module).href)});process.stdout.write(JSON.stringify(await ${call}));`;
 const ran=spawnSync(process.execPath,["-e",program],{encoding:"utf8",env:{...process.env,PATH:folder+delimiter+process.env.PATH}});
 expect(ran.status,ran.stderr).toBe(0);
 return JSON.parse(ran.stdout);
};

