import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {applyPatch,parsePatch} from "diff";
import fixture from "./door-preview-whole.fixture.json" with {type:"json"};
test("detached paid topology binds its exact snapshot-row source and 650 law",()=>{
 const base="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖼️preview/🚪️walk/",patch=parsePatch(readFileSync(import.meta.dir+"/door-preview-topology-draft.patch","utf8"));const get=(name:string)=>{const rows=patch.filter(x=>x.newFileName?.replace(/^b\//,"")===base+name);expect(rows.length).toBe(1);const text=applyPatch("",rows[0],{fuzzFactor:0});expect(text).not.toBe(false);return text as string};
 const owner=get("🧭️topology/🦀️.rs"),native=get("🧭️topology/🧪️tests/🦀️.rs");expect(owner).toContain("self.snapshot.model.read().surfaces.rank_observation_work_demand(rank)");expect(owner).toContain("address: snapshot as *const _ as usize");expect(owner).toContain("cx.consume_retained");expect(owner).toContain("next.visited != next.count");expect(owner).toContain("!compatible(anchor, edge)");expect(native).toContain("paid_snapshot_topology_accepts_shuffled_bestest_650");
 const model=JSON.parse(readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏛️bestest-650/🔋️model.json","utf8"));for(const row of fixture.faces){const surface=model.surfaces.find((v:any)=>v.id===row.host);expect(surface.class).toBe("ExteriorWall");expect(surface.vertices_m).toEqual(row.ring);expect(surface.vertices_m.length).toBe(4)}expect(fixture.faces[1].openings[0].family).toBe("door");expect(fixture.faces[1].openings[0].id).toBe(500);
});
