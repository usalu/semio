import { expect,test } from "bun:test";
import Ajv from "ajv";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧪️tests/🧫️fixtures/🔏️document-execution-target-lease-v1/🔣️.json";
import schema from "./ifc-hub-observation-projection.schema.json";
import { virtualGuardedProjectionCutV1, projectObservationV1 } from "./ifc-hub-observation-projection";

test("virtual production cut brackets selection and projects while guards live",async()=>{
 const source=await Bun.file("🌎️hub/🏗️bootstrap/🔑️access-grants/🦀️.rs").text(),cut=virtualGuardedProjectionCutV1(source);
 expect(cut.indexOf("observation_revision_before")).toBeLessThan(cut.indexOf("get_active_artifact_checkpoint"));
 expect(cut.indexOf("catalog_current.retain")).toBeLessThan(cut.indexOf("observation_revision_final"));
 expect(cut.indexOf("observation_revision_final")).toBeLessThan(cut.indexOf("Ok((authority.scope.clone()"));
 expect(cut).not.toContain("document_open_plans.issue");
 expect(cut).not.toContain("socket_grants.issue");
});

test("bounded nonsecret projection agrees with independent schema",()=>{
 const value=projectObservationV1(fixture.manifest,23,23,()=>true),ajv=new Ajv({strict:false});
 expect(ajv.validate(schema,value)).toBe(true);
 expect(Object.keys(value).sort()).toEqual(["catalogGeneration","checkpoint","descriptorDigestV1","directoryRevision","scope"]);
 expect(JSON.stringify(value)).not.toContain("receipt");
});

test("changed publication head or retired owner is refused",()=>{
 expect(()=>projectObservationV1(fixture.manifest,23,24,()=>true)).toThrow();
 expect(()=>projectObservationV1(fixture.manifest,23,23,()=>false)).toThrow();
 let n=0;expect(()=>projectObservationV1(fixture.manifest,23,23,()=>++n===1)).toThrow();
});

test("SQLite oracle exposes publication before the original first head sample", async()=>{
 const {Database}=await import("bun:sqlite"),db=new Database(":memory:");
 db.exec("CREATE TABLE hub_directory_event(seq INTEGER PRIMARY KEY); CREATE TABLE hub_artifact_checkpoint(space_id TEXT,document_id TEXT,active INTEGER,payload TEXT); INSERT INTO hub_directory_event VALUES(1); INSERT INTO hub_artifact_checkpoint VALUES('s','d',1,'old');");
 const head=()=>Number((db.query("SELECT MAX(seq) AS seq FROM hub_directory_event").get() as any).seq);
 const active=()=>String((db.query("SELECT payload FROM hub_artifact_checkpoint WHERE space_id = ?1 AND document_id = ?2 AND active = 1").get("s","d") as any).payload);
 const before=head(),chosen=active();
 db.transaction(()=>{db.run("UPDATE hub_artifact_checkpoint SET active=0 WHERE space_id='s' AND document_id='d'");db.run("INSERT INTO hub_artifact_checkpoint VALUES('s','d',1,'new')");db.run("INSERT INTO hub_directory_event VALUES(2)");})();
 const originalFirst=head(),originalFinal=head();
 expect(chosen).toBe("old");expect(active()).toBe("new");
 expect(originalFirst).toBe(originalFinal);
 expect(before).not.toBe(originalFinal);
 expect(()=>projectObservationV1(fixture.manifest,before,originalFinal,()=>true)).toThrow();
 db.close();
});

test("projection does not carry unrecognized fields from the source",()=>{
 const target=structuredClone(fixture.manifest);
 (target.scope as any).secret="do-not-export";
 (target.checkpoint as any).receipt="do-not-export";
 (target.checkpoint.baselineFrontier as any).secret="do-not-export";
 const value=projectObservationV1(target,23,23,()=>true);
 expect(JSON.stringify(value)).not.toContain("do-not-export");
});

test("SQLite observation rejects a retired connection and refreshes under a new owner",async()=>{
 const {Database}=await import("bun:sqlite"),db=new Database(":memory:");
 db.exec("CREATE TABLE hub_directory_event(seq INTEGER PRIMARY KEY); CREATE TABLE hub_artifact_checkpoint(space_id TEXT,document_id TEXT,active INTEGER,payload TEXT); INSERT INTO hub_directory_event VALUES(1);");
 const original=JSON.stringify(fixture.manifest);
 db.query("INSERT INTO hub_artifact_checkpoint VALUES(?1,?2,1,?3)").run("s","d",original);
 const head=()=>Number((db.query("SELECT MAX(seq) AS seq FROM hub_directory_event").get() as any).seq);
 const active=()=>JSON.parse(String((db.query("SELECT payload FROM hub_artifact_checkpoint WHERE space_id=?1 AND document_id=?2 AND active=1").get("s","d") as any).payload));
 let session={};const old=session,entered=Promise.withResolvers<void>(),release=Promise.withResolvers<void>();
 const pending=(async()=>{const before=head(),target=active();entered.resolve();await release.promise;return projectObservationV1(target,before,head(),()=>session===old);})();
 await entered.promise;session={};release.resolve();await expect(pending).rejects.toThrow();
 const newer=structuredClone(fixture.manifest);newer.checkpoint.checkpointId="a".repeat(64);
 db.transaction(()=>{db.run("UPDATE hub_artifact_checkpoint SET active=0 WHERE space_id='s' AND document_id='d'");db.query("INSERT INTO hub_artifact_checkpoint VALUES(?1,?2,1,?3)").run("s","d",JSON.stringify(newer));db.run("INSERT INTO hub_directory_event VALUES(2)");})();
 const fresh=session,before=head(),target=active(),result=projectObservationV1(target,before,head(),()=>session===fresh);
 expect(result.checkpoint.checkpointId).toBe("a".repeat(64));
 expect(()=>projectObservationV1(target,before,head(),()=>session===old)).toThrow();
 expect(JSON.stringify(result)).not.toContain("receipt");
 db.close();
});
