import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import joint from "./door-scene-joint.fixture.json" with {type:"json"};
import net from "./door-preview-whole.fixture.json" with {type:"json"};
import door from "./door-native-carrier.fixture.json" with {type:"json"};
test("ordered source hosts retain typed window and door opening rows",()=>{
 const path="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏛️bestest-650/🔋️model.json",model=JSON.parse(readFileSync(path,"utf8"));const windows=model.fenestrations,doors=[door.door];const rows=net.faces.flatMap(face=>{const w=windows.flatMap((item:any,rank:number)=>item.surface_id===face.host?[{host:face.host,family:"window",rank,id:item.id}]:[]),d=doors.flatMap((item:any,rank:number)=>item.surface_id===face.host?[{host:face.host,family:"door",rank,id:item.id}]:[]);return [...w,...d].map((row,bay)=>({...row,bay,offset:face.offset}));});
 expect(rows).toEqual([{host:40,family:"window",rank:0,id:50,bay:0,offset:0},{host:40,family:"window",rank:1,id:51,bay:1,offset:0},{host:41,family:"door",rank:0,id:500,bay:0,offset:8}]);expect(rows.map(r=>r.id)).toEqual([...joint.windows.map(w=>w.id),joint.door]);
 const source=readFileSync(import.meta.dir+"/door-preview-placement-topology.rs","utf8"),paid=source.slice(source.indexOf("pub fn step_paid(&mut self, source: &impl TopologySource"),source.indexOf("/// 🪪️ One internal host placement"));expect(paid.indexOf("cx.consume_retained")).toBeGreaterThan(-1);expect(paid.indexOf("cx.consume_retained")).toBeLessThan(paid.indexOf("self.step(source"));
 const placement=source.slice(source.indexOf("impl TopologyPlacement {"));expect(placement.indexOf("cx.consume_retained")).toBeLessThan(placement.indexOf("source.row(next.scan)"));expect(placement).toContain("TopologyPlacementEvent { rank, id: edge.id, offset: next.offset");expect(placement).toContain("energy preview placement source changed");
});
