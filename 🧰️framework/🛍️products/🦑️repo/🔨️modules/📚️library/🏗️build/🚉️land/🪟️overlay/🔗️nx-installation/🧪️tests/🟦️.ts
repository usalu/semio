/** 🔗️ Contract: a lane linked from the live tree holds the live `.nx` link to the Nx tooling image, so the local Nx a lane workspace resolves is the tooling Nx that carries the authorizer marker and never the Nx of the workspace's own dependency generation. */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {createRequire} from "node:module";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {requireTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import policy from "../../../🔣️.json" with {type:"json"};
import snapshotPolicy from "../../../../📸️snapshot/🔣️.json" with {type:"json"};
import {landLinkWorkspaceV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const scratches:string[]=[];
afterAll(()=>{for(const path of scratches)rmSync(path,{recursive:true,force:true});});
const put=(path:string,text:string)=>{mkdirSync(join(path,".."),{recursive:true});writeFileSync(path,text);};

test("the lane resolves the tooling Nx through the linked installation, as an independent realpath oracle does",async()=>{
 const base=realpathSync(mkdtempSync(join(tmpdir(),"nx-link-")));scratches.push(base);
 const live=join(base,"live"),lane=join(base,"lane"),generation=join(base,"generation");
 put(join(base,fixture.installation,fixture.entry),"tooling");put(join(generation,"node_modules","nx","bin","nx.js"),"generation");put(join(live,"package.json"),"{}");
 mkdirSync(join(live,".nx"),{recursive:true});symlinkSync(join(base,fixture.installation),join(live,".nx","installation"));
 symlinkSync(join(generation,"node_modules"),join(live,"node_modules"));mkdirSync(lane);
 await landLinkWorkspaceV1(live,lane,undefined,undefined,{...policy,overlay:{...policy.overlay,links:[".nx","node_modules"]}} as never);
 const resolved=createRequire(join(lane,".nx","installation","package.json")).resolve("nx/bin/nx.js");
 const oracle=JSON.parse(Bun.spawnSync([requireTestToolV1("python"),"-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json"),base]).stdout.toString()) as {resolved:string;same:boolean};
 expect(oracle.same).toBe(true);expect(realpathSync(resolved)).toBe(oracle.resolved);
});

test("the land links and the snapshot cut both name the Nx installation folder",()=>{
 expect(policy.overlay.links).toContain(".nx");expect(snapshotPolicy.excludedSegments).toContain(".nx");
});
