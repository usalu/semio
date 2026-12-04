import {snapshotTestRepoV1} from "../🚪️gate/🟦️.ts";
/** 🪨️ Contract: workspace paths resolve against the matching root, lane to lane and live to live. A Cargo workspace below a heavy member (`✏️s/🔌️plugins/...`), which the lane links to the live tree, is run on the live tree (the digest is reported, nothing is pinned), because a process there reports a live physical working directory that, taken relative to the lane root, reads `../../../../Documents/...` and is refused as "escapes repository"; a nested workspace below a copied member runs in the lane and its working directory stays inside the lane root.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative} from "node:path";
import {snapshotHeavyMemberOfV1,snapshotRunV1} from "../../🟦️.ts";

const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(realpathSync(tmpdir()),"semio-heavy-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const nested="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model",copied="✏️s/🧱️core/🗿️artifacts/🏢️model";
const live=(directory:string)=>{const root=join(directory,"live");for(const path of [nested,copied])write(root,path+"/Cargo.toml","[package]\n");write(root,"✏️s/Cargo.toml","[workspace]\n");write(root,"🧰️framework/a.ts","export const a=1;\n");write(root,"package.json","{}");write(root,"child.mjs",`import {writeFileSync} from "node:fs";writeFileSync(process.env.PROBE,JSON.stringify({cwd:process.cwd(),root:process.env.SEMIO_WORKSPACE_ROOT??null}));`);return root;};
const ports=(directory:string,root:string)=>({repoCommand:snapshotTestRepoV1,base:join(directory,"base"),heavyMembers:["🔌️plugins"],sleep:async()=>{},notice:()=>{},link:async(_live:string,lane:string)=>{symlinkSync(join(root,"✏️s/🔌️plugins"),join(lane,"✏️s/🔌️plugins"));}});
const run=(directory:string,root:string,cwd:string,probe:string)=>snapshotRunV1({root,cwd:join(root,cwd),operation:["cargo"],mode:"root",entry:join(root,"child.mjs"),arguments:[],environment:{...process.env,PROBE:probe,SEMIO_SOURCE_SNAPSHOT:undefined,SEMIO_LANGUAGE:undefined} as NodeJS.ProcessEnv,lane:"h95"},ports(directory,root));

test("a working directory below a heavy member is recognised, one below a copied member or outside every rust root is not",()=>{
 expect(snapshotHeavyMemberOfV1("/w","/w/"+nested,["🔌️plugins","node_modules"])).toBe("✏️s/🔌️plugins");
 expect(snapshotHeavyMemberOfV1("/w","/w/node_modules/p",["🔌️plugins","node_modules"])).toBe("node_modules");
 expect(snapshotHeavyMemberOfV1("/w","/w/"+copied,["🔌️plugins"])).toBeUndefined();
 expect(snapshotHeavyMemberOfV1("/w","/w/🧰️framework/a",["🔌️plugins"])).toBeUndefined();
 expect(snapshotHeavyMemberOfV1("/w","/elsewhere/✏️s/🔌️plugins/x",["🔌️plugins"])).toBeUndefined();
});

test("a Cargo workspace below a heavy member runs on the live tree: no lane child, the digest bound, live paths stay live",scratch(async directory=>{
 const root=live(directory),probe=join(directory,"probe.json"),outcome=await run(directory,root,nested,probe);
 expect(outcome.kind).toBe("inline");expect(outcome.kind==="inline"&&outcome.receipt?.mode).toBe("digest");expect(existsSync(probe)).toBe(false);
}));

test("a nested Cargo workspace below a copied member runs in the lane and its working directory stays inside the lane root",scratch(async directory=>{
 const root=live(directory),probe=join(directory,"probe.json"),outcome=await run(directory,root,copied,probe);
 expect(outcome.kind).toBe("spawned");if(outcome.kind!=="spawned")return;
 const seen=JSON.parse(readFileSync(probe,"utf8")) as {cwd:string;root:string},lane=realpathSync(outcome.receipt.snapshotRoot);
 expect(relative(lane,realpathSync(seen.cwd))).toBe(copied);expect(realpathSync(seen.root)).toBe(lane);
 expect(relative(lane,join(lane,copied,"Cargo.toml")).startsWith("..")).toBe(false);
}));
