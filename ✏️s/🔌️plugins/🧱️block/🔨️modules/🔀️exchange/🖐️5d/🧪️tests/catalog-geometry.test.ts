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
 const ruleIds=new Set<string>(),pairs=new Set<string>();
 for(const rule of wire.blockSource?.compatibility??[]){
  if(ruleIds.has(rule.id)) throw Error("duplicate-compatibility-id");
  ruleIds.add(rule.id);
  const pair=JSON.stringify([rule.source,rule.target]);
  if(pairs.has(pair)) throw Error("duplicate-compatibility-pair");
  pairs.add(pair);
 }
 const ids = new Set<string>(); for (const row of wire.gripKinds) { if (ids.has(row.id)) throw Error("duplicate-grip-kind-id"); ids.add(row.id); }
 const grips = new Set<string>(); for (const row of wire.grips) { if (grips.has(row.id)) throw Error("duplicate-grip-id"); grips.add(row.id); if (!ids.has(row.gripKind)) throw Error("unresolved-grip-kind"); }
 const representationIds = new Set<string>();
 for (const row of wire.representations) {
   if (representationIds.has(row.id)) throw Error("duplicate-representation-id");
   representationIds.add(row.id);
 }
 const visit = (x: unknown) => { if (typeof x === "string") checkText(x); else if (Array.isArray(x)) x.forEach(visit); else if (x && typeof x === "object") Object.values(x).forEach(visit); };
 visit({...wire, representations: wire.representations.map(({url, ...row}: any) => row)}); finite(wire); if (encoded.encode(JSON.stringify(wire)).length > 16384) throw Error("encoded-budget-exceeded");
 return {id:wire.partKind.id,blockSource:wire.blockSource,attributes:wire.attributes,authors:wire.authors,presentation2d:wire.presentation2d,presentation3d:wire.presentation3d,representations:wire.representations,gripKinds:wire.gripKinds,grips:wire.grips.map((g:any)=>({id:g.id,gripKind:g.gripKind,angle2d:g.angle,radius2d:g.radius2d,point:g.position,direction:g.direction,radius:g.radius3d}))};
}
function produce(source: any) {
 const camera2d=[source.camera2d.x,source.camera2d.y,source.camera2d.zoom];
 const camera3d=[...source.camera3d.position,...source.camera3d.target,source.camera3d.zoom];
 const defaults=[0,0,1,0,0,0,0,0,0,1];
 const description=source.meta.description;
 const variant=source.partKind.variant??null;
 const compatibility=source.compatibility;
 const blockSource=[...camera2d,...camera3d].every((v,i)=>Object.is(v,defaults[i])) && description==="" && variant===null && compatibility.length===0 ?
   null : {camera2d:camera2d.map(word),camera3d:camera3d.map(word),description,variant,compatibility};
 const k=source.partKind, a=source.part2d, b=source.part3d;
 const n=(v:any)=>v==null?null:word(v), vec=(v:any)=>v==null?null:v.map(word);
 const wireAttributes=(rows:any[])=>rows.map((row:any)=>({...row,definition:row.definition??null}));
 const attributes=wireAttributes(source.attributes);
 const authors=source.authors.map((row:any)=>({...row,email:row.email??null}));
 const wire={schema:"block5d.catalog.geometry.v2",blockSource,attributes,authors,partKind:{id:k.id,name:k.name,label:k.label,description:k.description,icon:k.icon??null,unit:k.unit??null},presentation2d:{shape:a.shape??null,radius:n(a.radius),width:n(a.width),height:n(a.height),color:a.color??null,iconKind:a.iconKind??null},presentation3d:{orientation:vec(b.orientation),scale:vec(b.scale)},grips:source.grips.map((g:any)=>({id:g.id,gripKind:g.gripKind,angle:word(g.angle),radius2d:word(g.radius2d),position:g.position.map(word),direction:g.direction.map(word),radius3d:word(g.radius3d)})),gripKinds:source.gripKinds, representations:source.representations.map((row:any)=>({
   id:row.id,name:row.name,url:row.meshUrl??null,tags:row.tags,lod:row.lod??null,description:row.description,attributes:wireAttributes(row.attributes)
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
 expect(puzzle.blockSource).toEqual(fixture.wire.blockSource);
 expect(puzzle.attributes).toEqual(fixture.wire.attributes);
 expect(puzzle.authors.map((row:any)=>row.email)).toEqual([null,"","example@example.com"]);
 expect(puzzle.representations[0].attributes).toEqual([{key:"finish",value:"reference only",definition:null}]);
 expect(puzzle.representations[1].attributes).toEqual(fixture.wire.representations[1].attributes);
 const reordered=structuredClone(fixture.wire); reordered.representations.reverse();
 expect(admit(reordered).representations[0].attributes[0].value).toBe("émaillé");
 reordered.representations[0].attributes=Array(33).fill(fixture.wire.representations[0].attributes[0]);
 expect(()=>admit(reordered)).toThrow("invalid-wire");
 expect(puzzle.representations.map((row:any)=>row.id)).toEqual(fixture.expected.representationIds);
 expect(puzzle.representations.find((row:any)=>row.url !== null).url).toBe("/mesh/🧊️capsule_J.glb");
 for (let i=0;i<puzzle.grips.length;i++) { const a=puzzle.grips[i],b=fixture.wire.grips[i]; expect([a.angle2d,a.radius2d,a.point,a.direction,a.radius]).toEqual([b.angle,b.radius2d,b.position,b.direction,b.radius3d]); }
});
test("authored and malformed inputs refuse before publication",()=>{
 const bytes=readFileSync(fixture.authoredSource.path); expect(createHash("sha256").update(bytes).digest("hex")).toBe(fixture.authoredSource.sha256);
 const authored = produce(JSON.parse(bytes.toString()));
 expect(authored.blockSource?.camera2d).toEqual([230.7,93.5,2].map(word));
 expect(authored.gripKinds[0].defaultRopeKind).toBe(fixture.authoredSource.defaultRopeKind);
 const altered=structuredClone(fixture.wire); altered.grips[1].id=altered.grips[0].id; expect(()=>admit(altered)).toThrow("duplicate-grip-id");
 altered.grips[1].id="g-two"; altered.grips[1].gripKind="missing"; expect(()=>admit(altered)).toThrow("unresolved-grip-kind");
 altered.grips[1].gripKind="gk-b"; altered.grips[1].angle={bits:"7ff0000000000000"}; expect(()=>admit(altered)).toThrow("nonfinite-binary64");
 const unknown=structuredClone(fixture.wire); unknown.extra=true; expect(()=>admit(unknown)).toThrow("invalid-wire");
 expect(admit(produce(fixture.source)).blockSource.variant).toBe("édition 🧊");
 const rope=structuredClone(fixture.source); rope.gripKinds[0].defaultRopeKind="rope.link"; expect(produce(rope).gripKinds[0].defaultRopeKind).toBe("rope.link");
});

test("unsupported fields and size bounds reject before publication",()=>{
 const foreign=structuredClone(fixture.wire); foreign.schema="another.catalog"; expect(()=>admit(foreign)).toThrow("invalid-wire");
 const ropeWire=structuredClone(fixture.wire); ropeWire.gripKinds[0].defaultRopeKind="rope.link"; expect(admit(ropeWire).gripKinds[0].defaultRopeKind).toBe("rope.link");
 const duplicate=structuredClone(fixture.wire);
 duplicate.blockSource.compatibility[1].id=duplicate.blockSource.compatibility[0].id;
 expect(()=>admit(duplicate)).toThrow("duplicate-compatibility-id");
 duplicate.blockSource.compatibility[1]={...duplicate.blockSource.compatibility[0],id:"fresh-id"};
 expect(()=>admit(duplicate)).toThrow("duplicate-compatibility-pair");
 const camera=structuredClone(fixture.source); camera.camera2d.x=Infinity;
 expect(()=>produce(camera)).toThrow("nonfinite-binary64");
 const nativeView=structuredClone(fixture.wire); nativeView.blockSource.camera2d.pop();
 expect(()=>admit(nativeView)).toThrow("invalid-wire");
 const defaults=structuredClone(fixture.source);
 defaults.camera2d={x:0,y:0,zoom:1}; defaults.camera3d={position:[0,0,0],target:[0,0,0],zoom:1}; defaults.meta.description=""; delete defaults.partKind.variant; defaults.compatibility=[];
 expect(produce(defaults).blockSource).toBeNull();
 defaults.partKind.variant="";
 expect(produce(defaults).blockSource?.variant).toBe("");
 defaults.partKind.variant="é".repeat(257);
 expect(()=>produce(defaults)).toThrow("string-budget-exceeded");
 const oversizedAttribution=structuredClone(fixture.wire);
 oversizedAttribution.authors=Array(33).fill(fixture.wire.authors[0]); expect(()=>admit(oversizedAttribution)).toThrow("invalid-wire");
 const oversizedAttribute=structuredClone(fixture.wire); oversizedAttribute.attributes[0].value="é".repeat(257);
 expect(()=>admit(oversizedAttribute)).toThrow("string-budget-exceeded");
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
 expect(produce(source).representations[1].attributes).toEqual([{key:"unit",value:"mm",definition:null}]);
});

test("Block catalog file survives the picker data URL transport with exact geometry", async () => {
 const { filename, mimeType, maximumBytes } = fixture.download;
 const file = new File([JSON.stringify(fixture.wire)], filename, { type: mimeType });
 expect(file.name).toMatch(/\.puzzle-catalog\.json$/i);
 expect(file.size).toBeLessThanOrEqual(maximumBytes);
 const bytes = new Uint8Array(await file.arrayBuffer());
 const transport = "data:" + file.type + ";base64," + Buffer.from(bytes).toString("base64");
 const response = await fetch(transport);
 expect(response.headers.get("content-type")?.split(";", 1)[0]).toBe(mimeType);
 expect(new Uint8Array(await response.arrayBuffer())).toEqual(bytes);
 const picked = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
 admit(picked);
 expect(picked.presentation2d.width.bits).toBe("8000000000000000");
 expect(picked.representations.map((row: { url: string | null }) => row.url)).toEqual(fixture.wire.representations.map((row: { url: string | null }) => row.url));
});


test("editing a placed grip leaves the authored Block grip geometry intact", () => {
 const edited = fixture.placement.editedGrip;
 const source = fixture.source.grips.find((row: { id: string }) => row.id === fixture.placement.gripId);
 expect(source).toBeDefined();
 expect(edited.id).not.toBe(source.id);
 expect(edited["2d"].angle).not.toBe(source.angle);
 expect(edited["2d"].radius).not.toBe(source.radius2d);
 expect(edited["3d"].position).not.toEqual(source.position);

 const authored = admit(produce(fixture.source)).grips;
 expect(authored).toEqual(fixture.wire.grips.map(({ id, gripKind, angle, radius2d, position, direction, radius3d }: {
   id: string; gripKind: string; angle: unknown; radius2d: unknown; position: unknown; direction: unknown; radius3d: unknown;
 }) => ({ id, gripKind, angle2d: angle, radius2d, point: position, direction, radius: radius3d })));
 expect(authored.some((row: { id: string }) => row.id === edited.id)).toBe(false);
});
