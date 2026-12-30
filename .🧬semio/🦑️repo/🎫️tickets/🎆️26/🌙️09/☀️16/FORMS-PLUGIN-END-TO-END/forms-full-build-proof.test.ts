import { expect, test } from "bun:test";
import { mkdir, mkdtemp, rm, writeFile, readFile } from "node:fs/promises";
import { join } from "node:path";
import fixture from "./forms-full-build-proof.json";
import { fullBuildWitnessV1, formsFullBuildDigestV1, copyVerifiedFullBuildV1 } from "./forms-full-build-proof.ts";

test("only a completed full coordinator with unique stage and output witness is accepted", () => {
 for (const row of fixture.rows) {
  const read = () => fullBuildWitnessV1(row.id, {id:row.id,command:row.command,state:row.state,exitCode:row.exitCode}, row.output);
  if(row.valid) expect(read()).toBe("a".repeat(64)); else expect(read).toThrow();
 }
 const row=fixture.rows[0]!; expect(()=>fullBuildWitnessV1("bad",{id:"bad",command:row.command,state:"finished",exitCode:0},row.output)).toThrow();
});

test("snapshot contains exactly witnessed bytes and refuses a changed package", async () => {
 const base=join(import.meta.dir,"🗑️generated"); await mkdir(base,{recursive:true}); const root=await mkdtemp(join(base,"full-proof-"));
 try {
  const source=join(root,"source"), copy=join(root,"copy"), bad=join(root,"bad"); await mkdir(source);
  await writeFile(join(source,"index.html"),"original");
  await writeFile(join(source,".semio-artifact.json"),JSON.stringify({version:1,owner:"os-dev:forms:react",files:["index.html"]}));
  const signal=new AbortController().signal, digest=await formsFullBuildDigestV1(source,signal);
  await copyVerifiedFullBuildV1(source,copy,digest,signal); expect(await readFile(join(copy,"index.html"),"utf8")).toBe("original");
  await writeFile(join(source,"index.html"),"changed");
  await expect(copyVerifiedFullBuildV1(source,bad,digest,signal)).rejects.toThrow();
 } finally { await rm(root,{recursive:true,force:true}); }
});

test("the Forms workspace lock receipt accepts either offline flag order and requires the exact owner", async () => {
 const { formsWorkspaceLockCommandV1 } = await import("./forms-full-build-proof.ts");
 const workspace = "/repo/semio";
 const manifest = "🌎️hub/🧩️compositions/📋️forms/Cargo.toml";
 const previous = `repo tools exec --cwd ${workspace} cargo -- update --workspace --offline --manifest-path ${manifest}`;
 const current = `repo tools exec --light cargo -- update --offline --workspace --manifest-path ${manifest}`;
 expect(formsWorkspaceLockCommandV1(previous, workspace)).toBe(true);
 expect(formsWorkspaceLockCommandV1(current, workspace)).toBe(true);
 expect(formsWorkspaceLockCommandV1(previous, "/different")).toBe(false);
 expect(formsWorkspaceLockCommandV1(current.replace("forms/Cargo.toml", "note/Cargo.toml"), workspace)).toBe(false);
 expect(formsWorkspaceLockCommandV1(current.replace("--offline ", ""), workspace)).toBe(false);
 expect(formsWorkspaceLockCommandV1(current + " --precise 1.0", workspace)).toBe(false);
});
