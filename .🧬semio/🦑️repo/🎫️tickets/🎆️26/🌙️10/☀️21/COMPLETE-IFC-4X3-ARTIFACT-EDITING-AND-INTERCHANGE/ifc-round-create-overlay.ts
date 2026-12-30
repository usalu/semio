import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any');
export const author=resolve(root,'🧬️schema/🏗️authoring/wall.ts'),schema=resolve(root,'🧬️schema/🏗️authoring/wall.schema.json'),app=resolve(root,'🧪️prototype/app.ts'),index=resolve(root,'🧪️prototype/index.html');
export const pins=new Map([[author,'505328350a05aaef0c98090e85a9cb6b60ed192b8fdcde4ab8b64543ece196d6'],[schema,'94051679e69a41490875f3fd8c9843f8ad098e2854fc122fbc79a13dbac3ad63'],[app,'bb9cabb7031b66c35f09d1fe8f9fde5e48d21a6dbdcf9851e30faddd2c28dbb4'],[index,'57dc51c27215320dbecfdaf08f2f20e1fd9f67b57702a35c15ead76dad0aba6e']]);
function replace(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error('round create anchor: '+a);return s.replace(a,b);}
export function schemaSource(s:string):string{
 s=replace(s,'"kind": { "enum": ["wall", "slab", "column"] }','"kind": { "enum": ["wall", "slab", "column", "round-column"] }');
 s=replace(s,'    "length": {','    "radius": { "type": "number", "exclusiveMinimum": 0 },\n    "length": {');
 s=replace(s,'    "name",\n    "length",\n    "thickness",\n    "height",','    "name",\n    "height",');
 return replace(s,'  "additionalProperties": false\n}','  "additionalProperties": false,\n  "allOf": [{\n    "if": { "properties": { "kind": { "const": "round-column" } }, "required": ["kind"] },\n    "then": { "required": ["radius"], "properties": { "length": false, "thickness": false } },\n    "else": { "required": ["length", "thickness"], "properties": { "radius": false } }\n  }]\n}');
}
export function indexSource(s:string){return replace(s,'                  <option value="column" id="prism-column"></option>','                  <option value="column" id="prism-column"></option>\n                  <option value="round-column" id="prism-round-column"></option>');}
export function authorSource(s:string){
 s=replace(s,`export type Ifc4x3PrismKind = "wall" | "slab" | "column" | "beam";
interface WallDimensions { name: string; length: number; thickness: number; height: number; kind?: Ifc4x3PrismKind }`,`export type Ifc4x3PrismKind = "wall" | "slab" | "column" | "beam" | "round-column";
type RectangularDimensions = { name: string; length: number; thickness: number; height: number; kind?: Exclude<Ifc4x3PrismKind,"round-column"> };
type RoundColumnDimensions = { name: string; radius: number; height: number; kind: "round-column" };
type WallDimensions = RectangularDimensions | RoundColumnDimensions;`);
 s=replace(s,'export interface Ifc4x3WallAuthoring extends WallDimensions {','export type Ifc4x3WallAuthoring = WallDimensions & {');
 s=replace(s,'export interface Ifc4x3WallInsertion extends WallDimensions {','export type Ifc4x3WallInsertion = WallDimensions & {');
 s=replace(s,'value.kind !== "column" && value.kind !== "beam")','value.kind !== "column" && value.kind !== "beam" && value.kind !== "round-column")');
 s=replace(s,'  if ([value.length, value.thickness, value.height].some(number => !Number.isFinite(number) || number <= 0)) throw Error("wall.input");','  const dimensions=value.kind==="round-column"?[value.radius,value.height]:[value.length,value.thickness,value.height];\n  if (dimensions.some(number => !Number.isFinite(number) || number <= 0)) throw Error("wall.input");');
 s=replace(s,'function positionedBeamAxis(add: AddEntity, value: WallDimensions, position: WallPosition)','function positionedBeamAxis(add: AddEntity, value: RectangularDimensions, position: WallPosition)');
 s=replace(s,'  const profile = add("IFCRECTANGLEPROFILEDEF", { ProfileType: en("AREA"), Position: profileAxis, XDim: ifcReal(value.kind === "beam" ? value.thickness : value.length), YDim: ifcReal(value.kind === "beam" ? value.height : value.thickness) });',`  const profile = value.kind === "round-column"
    ? add("IFCCIRCLEPROFILEDEF", { ProfileType: en("AREA"), Position: profileAxis, Radius: ifcReal(value.radius) })
    : add("IFCRECTANGLEPROFILEDEF", { ProfileType: en("AREA"), Position: profileAxis, XDim: ifcReal(value.kind === "beam" ? value.thickness : value.length), YDim: ifcReal(value.kind === "beam" ? value.height : value.thickness) });`);
 s=replace(s,'...(axis ? { Position: axis } : {})','...(axis && value.kind !== "round-column" ? { Position: axis } : {})');
 s=replace(s,'value.kind === "column" ? "IFCCOLUMN"','(value.kind === "column" || value.kind === "round-column") ? "IFCCOLUMN"');
 s=replace(s,'  if (!plain(input, ["firstId", "name", "length", "thickness", "height", "guids",',`  const round = !!input && Object.getOwnPropertyDescriptor(input,"kind")?.value === "round-column";
  if (!plain(input, ["firstId", "name", ...(round ? ["radius"] : ["length","thickness"]), "height", "guids",`);
 s=replace(s,'Object.getOwnPropertyDescriptor(input, "kind")?.value === "beam"','["beam","round-column"].includes(Object.getOwnPropertyDescriptor(input, "kind")?.value)');
 s=replace(s,'      const keys = ["name", "length", "thickness", "height", "position", "guid", "kind",',`      const round = Object.getOwnPropertyDescriptor(input,"kind")?.value === "round-column";
      const keys = ["name", ...(round ? ["radius"] : ["length","thickness"]), "height", "position", "guid", "kind",`);
 s=replace(s,'  if (!plain(input, ["name", "length", "thickness", "height", "position", "guid",',`  const round = !!input && Object.getOwnPropertyDescriptor(input,"kind")?.value === "round-column";
  if (!plain(input, ["name", ...(round ? ["radius"] : ["length","thickness"]), "height", "position", "guid",`);
 s=replace(s,`  const wallInput = { ...input, length: sourceUnit(input.length), thickness: sourceUnit(input.thickness), height: sourceUnit(input.height),
    position: { x: sourceUnit(input.position.x), y: sourceUnit(input.position.y) } };`,`  const position = { x: sourceUnit(input.position.x), y: sourceUnit(input.position.y) };
  const wallInput = input.kind === "round-column"
    ? { ...input, radius: sourceUnit(input.radius), height: sourceUnit(input.height), position }
    : { ...input, length: sourceUnit(input.length), thickness: sourceUnit(input.thickness), height: sourceUnit(input.height), position };`);
 return s;
}
export function appSource(s:string){
 s=replace(s,'prismColumn: "Column", prismBeam: "Beam",','prismColumn: "Column", prismRoundColumn: "Round column", prismRadius: "Radius (m)", roundColumnStale: "The document or destination changed. Review the column and retry.", prismBeam: "Beam",');
 s=replace(s,'prismColumn: "Stütze", prismBeam: "Träger",','prismColumn: "Stütze", prismRoundColumn: "Runde Stütze", prismRadius: "Radius (m)", roundColumnStale: "Das Dokument oder Zielgeschoss wurde geändert. Prüfen Sie die Stütze und versuchen Sie es erneut.", prismBeam: "Träger",');
 s=replace(s,'column: ["0.4", "0.4", "3"], beam:', 'column: ["0.4", "0.4", "3"], "round-column": ["0.2", "0.4", "3"], beam:');
 s=replace(s,'  element("prism-column").textContent = text.prismColumn;','  element("prism-column").textContent = text.prismColumn;\n  element("prism-round-column").textContent = text.prismRoundColumn;');
 s=replace(s,'  const slab = activePrism === "slab", column = activePrism === "column", beam = activePrism === "beam";',`  const slab = activePrism === "slab", round = activePrism === "round-column", column = activePrism === "column" || round, beam = activePrism === "beam";
  wallThickness.disabled = round;
  wallThickness.closest("label")!.hidden = round;`);
 s=replace(s,'  element("wall-length-label").textContent = column ? text.columnWidth : text.wallLength;','  element("wall-length-label").textContent = round ? text.prismRadius : column ? text.columnWidth : text.wallLength;');
 s=replace(s,'next !== "column" && next !== "beam"','next !== "column" && next !== "beam" && next !== "round-column"');
 s=replace(s,`  const input = { kind: activePrism, name: wallName.value || wallName.placeholder, length: wallLength.valueAsNumber,
    thickness: wallThickness.valueAsNumber, height: wallHeight.valueAsNumber,
    position: { x: wallX.valueAsNumber, y: wallY.valueAsNumber },
  };`,`  const common = { name: wallName.value || wallName.placeholder, height: wallHeight.valueAsNumber, position: { x: wallX.valueAsNumber, y: wallY.valueAsNumber } };
  const input = activePrism === "round-column"
    ? { ...common, kind: "round-column" as const, radius: wallLength.valueAsNumber }
    : { ...common, kind: activePrism, length: wallLength.valueAsNumber, thickness: wallThickness.valueAsNumber };`);
 s=replace(s,'  if (input.kind === "beam") {','  if (input.kind === "beam" || input.kind === "round-column") {');
 s=replace(s,'throw new Error("beam.stale");\n      };',`throw new Error(input.kind === "round-column" ? "round-column.stale" : "beam.stale");
      };`);
 s=replace(s,'      const staged = stageEdit(current, control);\n      const edit = await history.executeAsync({ mutation: "applyDiff", diff }, revision, options, async (event, snapshot) => { await staged.inspect(event, snapshot); check(); });',`      const authored = input.kind === "round-column" ? diff.entities?.added?.filter(row=>row.entity.name==="IFCCOLUMN") : undefined;
      if(input.kind === "round-column" && authored?.length !== 1)throw Error("column.section-unrepresentable");
      const staged = stageEdit(current, control, authored ? {columnSection:{product:authored[0]!.entity.id,kind:"round-column"}} : {});
      const edit = await history.executeAsync({ mutation: "applyDiff", diff }, revision, options, async (event, snapshot) => { await staged.inspect(event, snapshot); check(); });`);
 s=replace(s,'      else if (failure instanceof Error && failure.message === "beam.stale") setStatus("beamStale");','      else if (failure instanceof Error && failure.message === "beam.stale") setStatus("beamStale");\n      else if (failure instanceof Error && failure.message === "round-column.stale") setStatus("roundColumnStale");');
 return s;
}
export function register(){const transforms=new Map([[author,authorSource],[schema,schemaSource],[app,appSource],[index,indexSource]]);const sources=new Map([...pins].map(([path,hash])=>{const s=readFileSync(path,'utf8');if(createHash('sha256').update(s).digest('hex')!==hash)throw Error('round create preimage changed '+path);return[path,transforms.get(path)!(s)] as const;}));plugin({name:'round-create',setup(build){for(const [path,contents] of sources){if(path===index||path===schema)continue;const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(path)}));}}});}
