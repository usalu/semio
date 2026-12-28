import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {STAGE_RUN_PROTOCOL_V1,withStageOverlayV1} from "../../🟦️.ts";
import {readLandPolicyV1} from "../../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const put=(root:string,files:Record<string,string>)=>{for(const[path,text]of Object.entries(files)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}};
const walk=(root:string):Record<string,string>=>JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),root,fixture.realFolder],{encoding:"utf8"}).stdout);

const scene=async(body:(context:{live:string;run:(build?:(root:string,overlay:string)=>Promise<void>,notice?:(line:string)=>void)=>Promise<string>;built:string[][]})=>Promise<void>)=>{
 const directory=mkdtempSync(join(tmpdir(),"stage-interrupted-")),live=join(directory,"live"),stage=join(directory,"stage"),built:string[][]=[];
 put(live,fixture.live);mkdirSync(join(stage,"tree"),{recursive:true});
 writeFileSync(join(stage,"stage.json"),JSON.stringify({version:1,id:"stage",lane:"T1",title:"interrupted",bases:{},deletes:[]}));
 let seq=1;const stamp={epoch:"0123456789abcdef"};
 const journal={excluder:()=>()=>false,cursor:async()=>({...stamp,seq}),since:async()=>({exact:true as const,cursor:{...stamp,seq:++seq},rows:[["m",0,fixture.changed.path]]})};
 const run=async(build?:(root:string,overlay:string)=>Promise<void>,notice?:(line:string)=>void)=>await withStageOverlayV1({root:live,directory:stage,files:[],language:"en",environment:{},...notice?{notice}:{}},{rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},overlayBase:join(directory,"base"),policy:readLandPolicyV1(),journal:journal as never,build:(async(root:string,overlay:string,_changeset:unknown,_ports:unknown,limits:{overlay:{rustRoots:string[]}})=>{built.push(limits.overlay.rustRoots);mkdirSync(overlay,{recursive:true});writeFileSync(join(overlay,".land-overlay"),"1\n");await build?.(root,overlay);}) as never},async overlay=>overlay);
 try{await body({live,run,built});}finally{rmSync(directory,{recursive:true,force:true});}
};

test("a run killed while the real folders were set aside leaves an overlay the next run sets aside",()=>scene(async({live,run,built})=>{
 const overlay=await run(),folder=fixture.realFolder;
 expect(walk(overlay)).toEqual(walk(live));
 mkdirSync(overlay+STAGE_RUN_PROTOCOL_V1.realSuffix,{recursive:true});
 renameSync(join(overlay,folder),join(overlay+STAGE_RUN_PROTOCOL_V1.realSuffix,folder));
 put(overlay,fixture.partial);
 put(live,{[fixture.changed.path]:fixture.changed.text});
 await run();
 expect(walk(overlay)).toEqual(walk(live));
 expect(built.every(roots=>!roots.includes(folder))).toBe(true);
}));

test("a journal run that mirrors a real folder from nothing keeps no sync record until it is complete",()=>scene(async({run})=>{
 const overlay=await run(),manifest=overlay+".sync.json",seen:boolean[]=[],named:boolean[]=[];
 rmSync(join(overlay,fixture.realFolder),{recursive:true});
 await run(undefined,line=>{if(!line.includes(fixture.realFolder))return;named.push(existsSync(manifest));if(line.includes("mirroring"))seen.push(existsSync(manifest));});
 expect(seen).toEqual([false]);
 expect(named).not.toContain(true);
 expect(existsSync(manifest)).toBe(true);
}));
