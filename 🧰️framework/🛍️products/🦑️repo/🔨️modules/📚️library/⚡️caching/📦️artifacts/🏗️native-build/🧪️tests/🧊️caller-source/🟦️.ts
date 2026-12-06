/** 🧊️ Contract: a Cargo source that is the caller's own issued command snapshot needs no retained-checkout proof, a foreign directory still does, and a manifest of that snapshot is read against the snapshot root, never against the original checkout it copies.
 * @see ../../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {repositoryCargoSourceEnvironmentV1} from "../../🟦️.ts";
import {cargoWorkspaceForManifest} from "../../../../../🗂️workspaces/🦀️cargo/🟦️.ts";
import {sourceRootOfV1} from "../../../../💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/⚙️configuration/🟦️.ts";

const base=realpathSync(mkdtempSync(join(tmpdir(),"caller-source-"))),live=join(base,"live"),lane=join(base,"lane"),foreign=join(base,"foreign"),manifest=join(lane,"scheduler/Cargo.toml");
for(const root of [live,lane,foreign]){mkdirSync(join(root,"scheduler"),{recursive:true});writeFileSync(join(root,"Cargo.toml"),'[workspace]\nmembers=["scheduler"]\n');writeFileSync(join(root,"scheduler/Cargo.toml"),'[package]\nname="scheduler"\nversion="0.0.0"\n');}
afterAll(()=>rmSync(base,{recursive:true,force:true}));

test("the caller's own command snapshot, the checkout itself and its original need no retained checkout proof",async()=>{
 const caller={workspaceRoot:lane,originalRoot:live};
 expect(await repositoryCargoSourceEnvironmentV1(caller,lane,live)).toEqual({});
 expect(await repositoryCargoSourceEnvironmentV1(caller,live,live)).toEqual({});
});

test("a directory that is neither the checkout nor the caller's snapshot still requires a retained checkout",async()=>{
 await expect(repositoryCargoSourceEnvironmentV1({workspaceRoot:lane,originalRoot:live},foreign,live)).rejects.toThrow("Retained Cargo source checkout required");
});

test("a manifest of the command snapshot belongs to the snapshot root and escapes the original checkout",()=>{
 expect(sourceRootOfV1({workspace:live,sourceRoot:lane,manifest})).toBe(lane);
 expect(cargoWorkspaceForManifest(lane,manifest).directory).toBe(".");
 expect(()=>cargoWorkspaceForManifest(live,manifest)).toThrow("Cargo workspace path escapes repository");
 expect(sourceRootOfV1({workspace:live,manifest})).toBe(live);
});
