import {expect,test} from "bun:test";
import {chmodSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {snapshotCloneTreeV1} from "../🟦️.ts";
import {landCloneTreeV1} from "../../../🚉️land/🪟️overlay/🟦️.ts";
import contract from "./🧬️native-clone.json" with {type:"json"};

const oracle=fileURLToPath(new URL("./🧮️native-clone.py",import.meta.url));
const binary=process.env.SEMIO_NATIVE_CLONE_TEST_REPO;
const scratch=(run:(root:string)=>Promise<void>)=>async()=>{const root=mkdtempSync(join(tmpdir(),"semio-clone-contract-"));try{await run(root);}finally{rmSync(root,{recursive:true,force:true});}};
const independent=(...args:string[])=>{const output=Bun.spawnSync([requireTestToolV1("python"),oracle,...args]);expect(output.exitCode,output.stderr.toString()).toBe(0);};

test.skipIf(process.platform!=="darwin"||!binary)("native clone route obeys the shared physical contract",async()=>{
 for(const row of contract.cases)await scratch(async root=>{
  independent("setup",root);
  const request={source:join(root,row.source),target:join(root,row.target)};
  const result=Bun.spawnSync([binary!,contract.operation],{stdin:Buffer.from(JSON.stringify(request)),env:process.env});
  expect(result.exitCode,`${row.id}: ${result.stderr.toString()}`).toBe(0);
  expect(JSON.parse(result.stdout.toString())).toEqual({cloned:row.cloned});
  independent("verify",root,row.id);
 })();
});

test.skipIf(process.platform!=="darwin"||!binary)("directory modes match macOS cp including setgid and sticky bits",scratch(async root=>{
 independent("directory-modes",root,binary!);
}));

for(const [name,copy] of [["snapshot",snapshotCloneTreeV1],["stage overlay",landCloneTreeV1]] as const)
test.skipIf(process.platform!=="darwin"||!binary)(name+" clone bridge invokes the real native actor",scratch(async root=>{
 independent("setup",root);
 const wrapper=join(root,"actor"),marker=join(root,"called"),keys=["SEMIO_TOOL_SOURCE_SNAPSHOT","SEMIO_CLONE_ACTOR","SEMIO_CLONE_MARKER"] as const;
 const previous=keys.map(key=>process.env[key]);
 writeFileSync(wrapper,"#!/bin/sh\nresult=$(\"$SEMIO_CLONE_ACTOR\" \"$@\") || exit 1\n[ \"$result\" = \"{\\\"cloned\\\":true}\" ] || exit 1\nprintf called > \"$SEMIO_CLONE_MARKER\"\nprintf %s \"$result\"\n");chmodSync(wrapper,0o700);
 process.env.SEMIO_TOOL_SOURCE_SNAPSHOT=wrapper;process.env.SEMIO_CLONE_ACTOR=binary;process.env.SEMIO_CLONE_MARKER=marker;
 try{await copy(join(root,"tree"),join(root,"copy"));expect(readFileSync(marker,"utf8")).toBe("called");independent("verify",root,"sibling");}
 finally{keys.forEach((key,i)=>{if(previous[i]===undefined)delete process.env[key];else process.env[key]=previous[i];});}
}));

test.skipIf(process.platform!=="darwin")("a declined native clone uses the ordinary fallback",scratch(async root=>{
 independent("setup",root);
 const wrapper=join(root,"decline"),marker=join(root,"declined"),previous=process.env.SEMIO_TOOL_SOURCE_SNAPSHOT,oldMarker=process.env.SEMIO_CLONE_MARKER;
 writeFileSync(wrapper,"#!/bin/sh\nprintf called > \"$SEMIO_CLONE_MARKER\"\nprintf \"{\\\"cloned\\\":false}\"\n");chmodSync(wrapper,0o700);
 process.env.SEMIO_TOOL_SOURCE_SNAPSHOT=wrapper;process.env.SEMIO_CLONE_MARKER=marker;
 try{await snapshotCloneTreeV1(join(root,"tree"),join(root,"copy"));expect(readFileSync(marker,"utf8")).toBe("called");independent("verify",root,"sibling");}
 finally{if(previous===undefined)delete process.env.SEMIO_TOOL_SOURCE_SNAPSHOT;else process.env.SEMIO_TOOL_SOURCE_SNAPSHOT=previous;if(oldMarker===undefined)delete process.env.SEMIO_CLONE_MARKER;else process.env.SEMIO_CLONE_MARKER=oldMarker;}
}));

test.skipIf(process.platform!=="darwin")("ordinary Darwin clone preserves bytes, links and refuses overlap",scratch(async root=>{
 independent("setup",root);
 await expect(snapshotCloneTreeV1(join(root,"tree"),join(root,"tree/child"))).rejects.toThrow();
 independent("verify",root,"overlap-child");
 await snapshotCloneTreeV1(join(root,"tree"),join(root,"copy"));
 independent("verify",root,"sibling");
}));

test("ordinary public clone preserves physical bytes, links and modes through fallback",scratch(async root=>{
 independent("setup",root);
 await snapshotCloneTreeV1(join(root,"tree"),join(root,"copy"),undefined,{platform:"fallback"});
 independent("verify",root,"sibling");
}));

test("an already cancelled public clone does not touch source or target",scratch(async root=>{
 independent("setup",root);
 const abort=new AbortController(),reason=Error("cancelled before clone");abort.abort(reason);
 await expect(snapshotCloneTreeV1(join(root,"tree"),join(root,"copy"),abort.signal)).rejects.toBe(reason);
 independent("verify",root,"root-symlink");
 expect(readFileSync(join(root,"occupied/keep"),"utf8")).toBe("preserve");
}));
