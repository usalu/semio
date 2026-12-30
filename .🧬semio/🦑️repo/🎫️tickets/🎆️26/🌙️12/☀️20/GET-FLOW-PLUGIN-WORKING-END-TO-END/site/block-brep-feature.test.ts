import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {resolve} from "node:path";
import fixture from "./block-brep-feature-cases.json";
import schema from "./block-brep-feature-schema.json";
const block="✏️s/🔌️plugins/🧱️block/🌉️hubs/";
const snapshot="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/📸️snapshot/📦️packages/🦀️rust/";
const base="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/📦️packages/🦀️rust/";
test("Block BRep feature reaches the real owned snapshot and geometry owner",async()=>{
 const valid=new Ajv().compile(schema);expect(valid(fixture),JSON.stringify(valid.errors)).toBe(true);
 const manifests=await Promise.all([block+"📦️packages/🦀️rust/",snapshot,base].map(async p=>Bun.TOML.parse(await Bun.file(p+"Cargo.toml").text()) as any));
 const [blockManifest,snapshotManifest,baseManifest]=manifests,db=new Database(":memory:");
 try{
  db.exec("create table edges(owner text, feature text, member text)");
  const insert=db.prepare("insert into edges values(?,?,?)");
  for(const [owner,m] of [["block",blockManifest],["snapshot",snapshotManifest]] as const)for(const [feature,members] of Object.entries(m.features) as [string,string[]][])for(const member of members)insert.run(owner,feature,member);
  const query=db.query("select count(*) n from edges where owner=? and feature=? and member=?");
  for(const edge of fixture.edges)expect((query.get(edge.owner,edge.feature,edge.member) as {n:number}).n).toBe(1);
  const dep=blockManifest.dependencies["semio-s-artifact-stdio-semio-brep-snapshot"];expect(dep.optional).toBe(true);
  expect(resolve(block+"📦️packages/🦀️rust/",dep.path)).toBe(resolve(snapshot));
  expect(snapshotManifest.package.name).toBe("semio-s-artifact-stdio-semio-brep-snapshot");
  expect(baseManifest.features).toHaveProperty("geometry-owned-receiving");
  expect(blockManifest.features.brep).not.toContain("semio-s-artifact-stdio-semio-brep-schema/owned-receiving");
  expect(await Bun.file(block+"🧊️brep/🦀️.rs").text()).toContain("pub use semio_s_artifact_stdio_semio_brep_snapshot::original_receiving::OriginalBrepReceiving;");
  const source=await Bun.file(snapshot+"🦀️.rs").text();
  expect(source).toContain('#[cfg(feature = "owned-receiving")]');
  expect(source).toContain("pub mod original_receiving;");
  expect(source).toContain("OriginalArtifactPackReceiving for schema::snapshot::SemioBrepSnapshot");
 }finally{db.close()}
});
