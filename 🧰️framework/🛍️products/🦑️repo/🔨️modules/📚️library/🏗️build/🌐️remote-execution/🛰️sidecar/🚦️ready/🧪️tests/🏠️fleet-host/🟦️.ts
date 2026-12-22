import {expect,test} from "bun:test";
import {existsSync,readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {READY_STAGES_V1,readyStageCommandV1} from "../../🟦️.ts";
import {READY_DEGRADED_POLICY_V1} from "../../🩹️degraded/🟦️.ts";
import {readySourceRootPathsV1} from "../../📂️source-roots/🟦️.ts";

const consent="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent",entry=`${consent}/🔏️identity/📜️script.ts`,checkout=((start:string)=>{let at=start;while(!existsSync(join(at,"global.json")))at=dirname(at);return at;})(import.meta.dir);

/** 🏠️ The fleet host makes itself: the stage `fleet-host` runs the readiness entry of the host (`ensure` of the identity script, the command provisioning runs too) right before `worker-status`, whose install refuses without an executable host, so a worker provisioned before the host existed gets it without a person; a failed host withholds nothing but skips `worker-status`.
 * @see ../../../../../🏡️resident/🔐️consent/🏠️host/🚦️readiness/🟦️.ts */
test("the fleet host stage runs the host entry right before the worker status stage",()=>{
 const names=READY_STAGES_V1.map(stage=>stage.name),stage=READY_STAGES_V1.find(row=>row.name==="fleet-host")!;
 expect(names.indexOf("fleet-host")).toBe(names.indexOf("worker-status")-1);
 expect([stage.kind,stage.arguments,stage.sourceRoots]).toEqual(["repo",[entry,"ensure"],[`${consent}/🏠️host`,`${consent}/🔏️identity`]]);
 expect(stage.timeoutMilliseconds).toBeLessThanOrEqual(600_000);
 expect(READY_DEGRADED_POLICY_V1.stages["fleet-host" as keyof typeof READY_DEGRADED_POLICY_V1.stages]).toEqual({skips:["worker-status"],withholds:[]});
 const command=readyStageCommandV1(stage,"/w","/h",{SEMIO_LANGUAGE:"en",PATH:""});
 if(command!==undefined)expect(command.args).toEqual(stage.arguments);
});

test("provisioning runs the same entry, not a copy",()=>{
 const script=readFileSync(join(checkout,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🥾️provision/🐚️.sh"),"utf8"),body=/\nensure_identity\(\) \{\n([\s\S]*?)\n\}\n/u.exec(script)![1]!;
 const stage=READY_STAGES_V1.find(row=>row.name==="fleet-host")!;
 expect(body).toContain(`script="$WORKTREE/$MODULES/${stage.arguments[0]!.split("/🔨️modules/")[1]}"`);
 expect(body).toContain(`repo "$script" ${stage.arguments[1]}`);
 for(const needle of["Files & Folders","Documents Folder","Network Volumes","never Full Disk Access"])expect(body).toContain(needle);
});

test("the host and identity sources are the inputs of the stage, their tests are not",()=>{
 const paths=readySourceRootPathsV1(checkout,[`${consent}/🏠️host`,`${consent}/🔏️identity`]);
 for(const file of["🏠️host/host.c","🏠️host/🟨️.mjs","🏠️host/🚦️readiness/🟦️.ts","🏠️host/🚦️readiness/🧬️schema/🔣️.json","🔏️identity/📜️script.ts","🔏️identity/🧬️schema/🔣️.json"])expect(paths).toContain(`${consent}/${file}`);
 expect(paths.filter(path=>path.includes("🧪️"))).toEqual([]);
});
