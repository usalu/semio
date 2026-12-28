import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { Validator } from "jsonschema";
const root = "✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🖐️5d/";
const read = (path: string) => JSON.parse(readFileSync(path, "utf8"));
const schema = read(root + "🧬️schema/🔣️.json");
const fixture = read(root + "🧪️tests/🔣️catalog-geometry.json");
const blockRoot = "✏️s/🔌️plugins/🧱️block/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const artifact = read(blockRoot + "🔣️.json"), snapshot = read(blockRoot + "📸️snapshot/🔣️.json");
const validator = new Validator(); validator.addSchema(artifact, artifact.$id);
const encoded = new TextEncoder();
const word = (input: number | {bits:string}) => {
 if (typeof input !== "number") { const value = Number.parseInt(input.bits.slice(0, 3), 16); if ((value & 0x7ff) === 0x7ff) throw Error("nonfinite-binary64"); return input; }
 if (!Number.isFinite(input)) throw Error("nonfinite-binary64");
 const bytes = new ArrayBuffer(8), view = new DataView(bytes); view.setFloat64(0,input,false);
 return {bits:Array.from(new Uint8Array(bytes), x => x.toString(16).padStart(2,"0")).join("")};
};
const checkText = (value: string) => { if (encoded.encode(value).length > 512) throw Error("string-budget-exceeded"); };
const finite = (value: unknown) => { if (Array.isArray(value)) return value.forEach(finite); if (!value || typeof value !== "object") return; const object=value as Record<string,unknown>; if (typeof object.bits === "string") { const b=object.bits as string; if ((Number.parseInt(b.slice(0,3),16) & 0x7ff) === 0x7ff) throw Error("nonfinite-binary64"); return; } for (const x of Object.values(object)) finite(x); };
function admit(wire: any) {
 if (!validator.validate(wire,schema).valid) throw Error("invalid-wire");
 const ids = new Set<string>(); for (const row of wire.gripKinds) { if (ids.has(row.id)) throw Error("duplicate-grip-kind-id"); ids.add(row.id); if (row.defaultRopeKind !== "") throw Error("rope-kind-unresolved"); }
 const grips = new Set<string>(); for (const row of wire.grips) { if (grips.has(row.id)) throw Error("duplicate-grip-id"); grips.add(row.id); if (!ids.has(row.gripKind)) throw Error("unresolved-grip-kind"); }
 const representationIds = new Set<string>();
 for (const row of wire.representations) {
   if (representationIds.has(row.id)) throw Error("duplicate-representation-id");
   representationIds.add(row.id);
 }
 const visit = (x: unknown) => { if (typeof x === "string") checkText(x); else if (Array.isArray(x)) x.forEach(visit); else if (x && typeof x === "object") Object.values(x).forEach(visit); };
 visit({...wire, representations: wire.representations.map(({url, ...row}: any) => row)}); finite(wire); if (encoded.encode(JSON.stringify(wire)).length > 16384) throw Error("encoded-budget-exceeded");
 return {id:wire.partKind.id,presentation2d:wire.presentation2d,presentation3d:wire.presentation3d,representations:wire.representations,gripKinds:wire.gripKinds,grips:wire.grips.map((g:any)=>({id:g.id,gripKind:g.gripKind,angle2d:g.angle,radius2d:g.radius2d,point:g.position,direction:g.direction,radius:g.radius3d}))};
}
function produce(source: any) {
 if (source.representations.some((row:any) => row.attributes.length)) throw Error("representation-attribution-unsupported");
 if (source.compatibility.length) throw Error("compatibility-identity-unsupported");
 if (source.partKind.variant != null) throw Error("source-variant-unsupported");
 if (source.attributes.length || source.authors.length) throw Error("attribution-unsupported");
 if (!Object.is(source.camera2d.x,0) || !Object.is(source.camera2d.y,0) || !Object.is(source.camera2d.zoom,1) || !source.camera3d.position.every((x:number)=>Object.is(x,0)) || !source.camera3d.target.every((x:number)=>Object.is(x,0)) || !Object.is(source.camera3d.zoom,1) || source.meta.description !== "") throw Error("source-view-unsupported");
 if (source.gripKinds.some((g:any)=>g.defaultRopeKind !== "")) throw Error("rope-kind-unresolved");
 const k=source.partKind, a=source.part2d, b=source.part3d;
 const n=(v:any)=>v==null?null:word(v), vec=(v:any)=>v==null?null:v.map(word);
 const wire={schema:"block5d.catalog.geometry.v2",partKind:{id:k.id,name:k.name,label:k.label,description:k.description,icon:k.icon??null,unit:k.unit??null},presentation2d:{shape:a.shape??null,radius:n(a.radius),width:n(a.width),height:n(a.height),color:a.color??null,iconKind:a.iconKind??null},presentation3d:{orientation:vec(b.orientation),scale:vec(b.scale)},grips:source.grips.map((g:any)=>({id:g.id,gripKind:g.gripKind,angle:word(g.angle),radius2d:word(g.radius2d),position:g.position.map(word),direction:g.direction.map(word),radius3d:word(g.radius3d)})),gripKinds:source.gripKinds, representations:source.representations.map((row:any)=>({
   id:row.id,name:row.name,url:row.meshUrl??null,tags:row.tags,lod:row.lod??null,description:row.description
 }))};
 admit(wire); return wire;
}
test("proposed geometry wire preserves exact source options, bits and identities",()=>{
 expect(validator.validate(fixture.source,snapshot).valid).toBe(true);
 expect(produce(fixture.source)).toEqual(fixture.wire);
 const puzzle=admit(fixture.wire); expect(puzzle.id).toBe(fixture.expected.partKindId);
 expect(puzzle.grips.map((x:any)=>x.id)).toEqual(fixture.expected.gripIds);
 expect(puzzle.gripKinds.map((x:any)=>x.id)).toEqual(fixture.expected.gripKindIds);
 expect(puzzle.presentation2d.width.bits).toBe("8000000000000000");
 expect(puzzle.representations.map((row:any)=>row.id)).toEqual(fixture.expected.representationIds);
 expect(puzzle.representations.find((row:any)=>row.url !== null).url).toBe("/mesh/🧊️capsule_J.glb");
 for (let i=0;i<puzzle.grips.length;i++) { const a=puzzle.grips[i],b=fixture.wire.grips[i]; expect([a.angle2d,a.radius2d,a.point,a.direction,a.radius]).toEqual([b.angle,b.radius2d,b.position,b.direction,b.radius3d]); }
});
test("authored and malformed inputs refuse before publication",()=>{
 const bytes=readFileSync(fixture.authoredSource.path); expect(createHash("sha256").update(bytes).digest("hex")).toBe(fixture.authoredSource.sha256);
 expect(()=>produce(JSON.parse(bytes.toString()))).toThrow(fixture.authoredSource.expectedRefusal);
 const altered=structuredClone(fixture.wire); altered.grips[1].id=altered.grips[0].id; expect(()=>admit(altered)).toThrow("duplicate-grip-id");
 altered.grips[1].id="g-two"; altered.grips[1].gripKind="missing"; expect(()=>admit(altered)).toThrow("unresolved-grip-kind");
 altered.grips[1].gripKind="gk-b"; altered.grips[1].angle={bits:"7ff0000000000000"}; expect(()=>admit(altered)).toThrow("nonfinite-binary64");
 const unknown=structuredClone(fixture.wire); unknown.extra=true; expect(()=>admit(unknown)).toThrow("invalid-wire");
 const variant=structuredClone(fixture.source); variant.partKind.variant="special"; expect(()=>produce(variant)).toThrow("source-variant-unsupported");
 const rope=structuredClone(fixture.source); rope.gripKinds[0].defaultRopeKind="rope.link"; expect(()=>produce(rope)).toThrow("rope-kind-unresolved");
});

test("unsupported fields and size bounds reject before publication",()=>{
 const foreign=structuredClone(fixture.wire); foreign.schema="another.catalog"; expect(()=>admit(foreign)).toThrow("invalid-wire");
 const ropeWire=structuredClone(fixture.wire); ropeWire.gripKinds[0].defaultRopeKind="rope.link"; expect(()=>admit(ropeWire)).toThrow("invalid-wire");
 const compatibility=structuredClone(fixture.source); compatibility.compatibility.push({id:"rule-a"}); expect(()=>produce(compatibility)).toThrow("compatibility-identity-unsupported");
 const camera=structuredClone(fixture.source); camera.camera2d.x=4; expect(()=>produce(camera)).toThrow("source-view-unsupported");
 camera.camera2d.x=-0; expect(()=>produce(camera)).toThrow("source-view-unsupported");
 const oversized=structuredClone(fixture.wire); oversized.grips=Array.from({length:32},(_,i)=>({...fixture.wire.grips[0],id:String(i).padStart(2,"0")+"x".repeat(500)})); expect(()=>admit(oversized)).toThrow("encoded-budget-exceeded");
 const utf8=structuredClone(fixture.wire); utf8.partKind.name="é".repeat(257); expect(()=>admit(utf8)).toThrow("string-budget-exceeded");
 const negativeInfinity=structuredClone(fixture.wire); negativeInfinity.grips[0].angle={bits:"fff0000000000000"}; expect(()=>admit(negativeInfinity)).toThrow("nonfinite-binary64");
});


test("representation identity, nullable sources and wire limits are checked", () => {
 const wire = structuredClone(fixture.wire);
 wire.representations[1].id = wire.representations[0].id;
 expect(() => admit(wire)).toThrow("duplicate-representation-id");
 wire.representations[1].id = "capsule-shell";
 wire.representations[1].url = "";
 expect(() => admit(wire)).toThrow("invalid-wire");
 wire.representations[1].url = "data:model/gltf-binary;base64," + "A".repeat(1024);
 expect(admit(wire).representations[1].url).toBe(wire.representations[1].url);
 wire.representations[1].url += "A".repeat(15000);
 expect(() => admit(wire)).toThrow("encoded-budget-exceeded");
 const source = structuredClone(fixture.source);
 source.representations[1].attributes = [{key:"unit",value:"mm"}];
 expect(() => produce(source)).toThrow("representation-attribution-unsupported");
});
