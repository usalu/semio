import {expect,test} from "bun:test";
import {existsSync,mkdtempSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {purgeScratchImageV1} from "./scratch-image.ts";

const attachedUnder=(directory:string):boolean=>String(Bun.spawnSync(["hdiutil","info"],{stdout:"pipe"}).stdout).includes(directory+"/");

test.skipIf(process.platform!=="darwin")("a cancelled scratch run leaves no attached image and no folder",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"h275-scratch-")),script=join(directory,"child.ts");
 await Bun.write(script,`import {guardScratchImageV1} from ${JSON.stringify(join(import.meta.dir,"scratch-image.ts"))};
const directory=${JSON.stringify(directory)},image=directory+"/i.dmg";guardScratchImageV1(directory);
Bun.spawnSync(["hdiutil","create","-size","16m","-type","UDIF","-layout","GPTSPUD","-fs","Case-sensitive APFS","-volname","h275","-ov",image]);
Bun.spawnSync(["hdiutil","attach","-nobrowse","-mountpoint",directory+"/m",image]);console.log("attached");setInterval(()=>{},1000);`);
 const child=Bun.spawn([process.execPath,script],{stdout:"pipe"});
 try{
  const reader=child.stdout.getReader();let seen="";
  while(!seen.includes("attached")){const chunk=await reader.read();if(chunk.done)break;seen+=new TextDecoder().decode(chunk.value);}
  expect(attachedUnder(directory),"the child attached its image").toBe(true);
  child.kill("SIGTERM");await child.exited;
  expect(attachedUnder(directory),"cancel detached the image").toBe(false);
  expect(existsSync(directory),"cancel deleted the folder").toBe(false);
 }finally{child.kill("SIGKILL");purgeScratchImageV1(directory);}
 expect(dirname(directory)).toBe(tmpdir());
},120000);
