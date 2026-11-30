import {existsSync,readdirSync,rmSync,statSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";

const run=(program:string,args:string[])=>{const result=Bun.spawnSync([program,...args],{stdout:"pipe",stderr:"pipe",timeout:120000});return{status:result.exitCode,out:String(result.stdout)};};

/** 🧹️ Detaches every attached image whose backing file lies under `directory` (forced, by image path, never by guessed mount point) and deletes the directory: safe to call twice, from a signal handler and from `finally`. */
export function purgeScratchImageV1(directory:string):void{
 const info=run("hdiutil",["info","-plist"]).out,entries=info.split("<key>image-path</key>").slice(1);
 for(const entry of entries){
  const path=/<string>([^<]*)<\/string>/u.exec(entry)?.[1];
  if(path===undefined||!path.startsWith(directory+"/"))continue;
  const device=/<key>dev-entry<\/key>\s*<string>(\/dev\/disk\d+)<\/string>/u.exec(entry)?.[1];
  if(device!==undefined)run("hdiutil",["detach",device,"-force"]);
 }
 rmSync(directory,{recursive:true,force:true});
}

/** 🧹️ Removes what an earlier run left that was cut without cleanup: scratch folders of this prefix older than ten minutes, detached first. */
export function sweepScratchImagesV1(prefix:string,now:number=Date.now()):number{
 let swept=0;
 for(const name of readdirSync(tmpdir())){
  if(!name.startsWith(prefix))continue;
  const directory=join(tmpdir(),name);
  try{if(now-statSync(directory).mtimeMs>600000&&existsSync(directory)){purgeScratchImageV1(directory);swept++;}}catch{}
 }
 return swept;
}

/** 🛑️ Makes SIGINT, SIGTERM and process exit purge the directory; the returned function removes the hooks. */
export function guardScratchImageV1(directory:string):()=>void{
 const purge=()=>purgeScratchImageV1(directory),stop=()=>{purge();process.exit(143);};
 process.on("exit",purge);process.on("SIGINT",stop);process.on("SIGTERM",stop);
 return()=>{process.off("exit",purge);process.off("SIGINT",stop);process.off("SIGTERM",stop);};
}
