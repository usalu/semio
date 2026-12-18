import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdir, mkdtemp, readFile, readdir, rm } from "node:fs/promises";
import { join } from "node:path";
import { runGuestMutation, verifyGuestMutation } from "./stock-command-journeys.mjs";

const rows = [
  { name: "exact Note write", command: "setGridVisible", prepared: 1, before: 1, after: 2, writes: 1, sameArtifact: true, expected: true },
  { name: "another revision", command: "setGridVisible", prepared: 1, before: 2, after: 3, writes: 1, sameArtifact: true, expected: false },
  { name: "no persisted revision", command: "setGridVisible", prepared: 1, before: 1, after: 1, writes: 1, sameArtifact: true, expected: false },
  { name: "no document operation", command: "setGridVisible", prepared: 1, before: 1, after: 2, writes: 0, sameArtifact: true, expected: false },
  { name: "wrong artifact", command: "setGridVisible", prepared: 1, before: 1, after: 2, writes: 1, sameArtifact: false, expected: false },
  { name: "different command", command: "addBlock", prepared: 1, before: 1, after: 2, writes: 1, sameArtifact: true, expected: false },
];

for (const row of rows) test(row.name, () => {
  const { command, prepared, before, after, writes, sameArtifact, expected } = row;
  const db = new Database(":memory:");
  try {
    const oracle = db.query(`SELECT ?1='setGridVisible' AND ?2=?3 AND ?4>?3 AND ?5>0 AND ?6 AS matches`)
      .get(command, prepared, before, after, writes, Number(sameArtifact));
    expect(Boolean(oracle.matches)).toBe(expected);
  } finally { db.close(); }
  const revision = (cursor, artifactId = "note") => ({ cursor, artifactId });
  const verify = () => verifyGuestMutation("setGridVisible", "note", {
    expectedRevision: revision(prepared),
  }, {
    status: "SUCCEEDED",
    revisionBefore: revision(before),
    revisionAfter: revision(after, sameArtifact ? "note" : "another"),
    untrusted: { content: { previewedAction: command, documentOps: writes } },
  });
  if (expected) expect(verify()).toEqual({ before, after });
  else expect(verify).toThrow();
});

test("Draw journey binds authored rectangle command and stable changed snapshots", async () => {
 const fixture = JSON.parse(await Bun.file(new URL("./draw-journey.fixture.json", import.meta.url)).text());
 using db = new Database(":memory:");
 const generated = join(import.meta.dirname, "🗑️generated");
 await mkdir(generated, { recursive: true });
 const exports = await mkdtemp(join(generated, "draw-oracle-test-"));
 let exported = 0;
 try { for (const row of fixture.cases) {
  const calls = [], artifactId = "draw-layer-test", capabilityId = `draw.${fixture.appId}.cmd.${fixture.command}`, revision = cursor => ({ artifactId, cursor });
  let snapshots = 0;
  const call = async (name, args) => {
   calls.push({ name, args });
   if (name === "artifact_create") return { status: "SUCCEEDED", artifactId, kind: fixture.kind, pluginId: fixture.pluginId, appId: fixture.appId, jobId: "job" };
   if (name === "artifact_open") return { artifactId, sessionDocument: { pluginId: fixture.pluginId, appId: fixture.appId } };
   if (name === "artifact_snapshot") { const value = [row.before, row.after, row.repeat][snapshots++]; return { artifactId, untrusted: { content: { packBase64: Buffer.from(value).toString("base64"), sprBase64: Buffer.from(value).toString("base64") } } }; }
   if (name === "capabilities_describe") return { id: capabilityId, owner: { pluginId: fixture.pluginId } };
   if (name === "action_prepare") return { capabilityId, preparedHandle: "prepared", expectedRevision: revision("1") };
   if (name === "action_invoke") return { capabilityId, status: "SUCCEEDED", revisionBefore: revision("1"), revisionAfter: revision("2"), untrusted: { content: { previewedAction: fixture.command, documentOps: "1" } } };
   throw Error(name);
  };
  const result = await runGuestMutation("draw-layer", "test", call, { evidenceDirectory: exports }).then(value => ({ value }), error => ({ error }));
  expect("value" in result, row.name).toBe(row.accepted);
  const oracle = db.query("select length(?1)>0 and length(?2)>0 and ?1<>?2 and ?2=?3 as accepted").get(row.before, row.after, row.repeat);
  expect("value" in result, row.name).toBe(Boolean(oracle.accepted));
  if (row.accepted) {
   expect(calls.map(x => x.name)).toEqual(["artifact_create", "artifact_open", "artifact_snapshot", "capabilities_describe", "action_prepare", "action_invoke", "artifact_snapshot", "artifact_snapshot"]);
   expect(calls.find(x => x.name === "action_prepare").args.input).toEqual(fixture.input);
   expect(result.value.snapshotChanged).toBe(true);
   expect(result.value.semanticLayerVerified).toBe(false);
   expect(result.value.drawOracleDirectory).toStartWith(join(exports, "draw-oracle-"));
   expect(await readFile(join(result.value.drawOracleDirectory, "before.pack"), "utf8")).toBe(row.before);
   expect(await readFile(join(result.value.drawOracleDirectory, "after.pack"), "utf8")).toBe(row.after);
   expect(JSON.parse(await readFile(join(result.value.drawOracleDirectory, "expect.json"), "utf8"))).toEqual({ layerDelta: 1, kind: "shape", shapeKind: "rect" });
   exported++;
  }
  expect(await readdir(exports)).toHaveLength(exported);
 } } finally { await rm(exports, { recursive: true, force: true }); }
});


test("journey binds successful creation and the opened document to the intended publisher",async()=>{
 const rows=JSON.parse(await Bun.file(new URL("./stock-command-journeys.fixture.json",import.meta.url)).text()),db=new Database(":memory:");
 try{for(const row of rows){const seen=[],artifactId="note-grid-test",appId="s.note.note@1/*#editor",capabilityId=`note.${appId}.cmd.setGridVisible`,revision=cursor=>({artifactId,headEditId:cursor==="1"?"old":"new",cursor});const call=async(name,args)=>{seen.push({name,args});if(name==="artifact_create")return{status:row.status,artifactId,kind:appId,pluginId:row.createdOwner,appId,jobId:"job"};if(name==="artifact_open")return{artifactId,sessionDocument:{pluginId:row.openedOwner,appId}};if(name==="capabilities_describe")return{id:capabilityId,owner:{pluginId:"note"}};if(name==="action_prepare")return{capabilityId,preparedHandle:"prepared",expectedRevision:revision("1")};if(name==="action_invoke")return{capabilityId,status:"SUCCEEDED",revisionBefore:revision("1"),revisionAfter:revision("2"),untrusted:{content:{previewedAction:"setGridVisible",documentOps:"1"}}};throw Error(name)};const success=await runGuestMutation("note-grid","test",call).then(()=>true,()=>false),oracle=db.query("select ?1=\"SUCCEEDED\" and ?2=\"note\" and ?3=\"note\" as ok").get(row.status,row.createdOwner,row.openedOwner);expect(success,row.id).toBe(row.expected);expect(success,row.id).toBe(Boolean(oracle.ok));if(row.status==="CANCELLED")expect(seen.map(x=>x.name)).toEqual(["artifact_create"]);if(success){expect(seen.map(x=>x.name)).toEqual(["artifact_create","artifact_open","capabilities_describe","action_prepare","action_invoke"]);expect(seen[0].args).toEqual({artifactId,kind:appId});expect(seen[3].args).toEqual({capabilityId,target:{artifactRef:artifactId,pluginId:"note",appId},input:{},context:{locale:"en",terminology:"native"}});expect(seen[4].args).toEqual({preparedActionHandle:"prepared",expectedRevision:revision("1")});}}}
 finally{db.close();}
});
