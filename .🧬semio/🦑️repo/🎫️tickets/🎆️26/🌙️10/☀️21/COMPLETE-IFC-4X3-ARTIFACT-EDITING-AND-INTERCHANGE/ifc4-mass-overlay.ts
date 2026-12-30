/** ⚖️ Compose a bounded private IFC4 mass candidate without changing ordinary files. */
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { plugin } from "bun";
const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc"), io = resolve(root, "🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io"), proto = resolve(root, "🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const one = (s: string, a: string, b: string) => { if (s.split(a).length !== 2) throw Error(`mass anchor: ${a}`); return s.replace(a, () => b); };
const duplicate = (s: string, a: string, b: string, convert: (v: string) => string) => { const start = s.indexOf(a), end = s.indexOf(b, start); if (start < 0 || end < 0 || s.indexOf(a, start + 1) >= 0) throw Error(`mass duplicate: ${a}`); return s.slice(0, end) + convert(s.slice(start, end)) + s.slice(end); };
export function massUpdates() {
  const updates = new Map<string, string>();
  const change = (path: string, fn: (s: string) => string) => { updates.set(path, fn(readFileSync(path, "utf8"))); };
  const unit = resolve(io, "project-measure-unit.ts");
  change(unit, s => {
    s = one(s, '|"temperature-celsius";', '|"temperature-celsius"|"mass";');
    s = one(s, 'dimension==="temperature-celsius"))throw', 'dimension==="temperature-celsius"||dimension==="mass"))throw');
    s = one(s, 'dimension==="angle"?"PLANEANGLEUNIT":"THERMODYNAMICTEMPERATUREUNIT"', 'dimension==="angle"?"PLANEANGLEUNIT":dimension==="mass"?"MASSUNIT":"THERMODYNAMICTEMPERATUREUNIT"');
    s = one(s, 'dimension==="angle"?"RADIAN":dimension==="temperature-celsius"', 'dimension==="angle"?"RADIAN":dimension==="mass"?"GRAM":dimension==="temperature-celsius"');
    s = one(s, '(dimension!=="length"&&prefix!==0)', '(dimension==="mass"?![0,3].includes(prefix):dimension!=="length"&&prefix!==0)');
    return one(s, 'scale10:prefix};', 'scale10:dimension==="mass"?prefix-3:prefix};');
  });
  const proof = resolve(root, "🔎️details/✏️edit/private_label.ts");
  change(proof, s => {
    s = one(s, '| "IFCTHERMODYNAMICTEMPERATUREMEASURE"): Promise', '| "IFCTHERMODYNAMICTEMPERATUREMEASURE" | "IFCMASSMEASURE"): Promise');
    s = s.replaceAll('expected==="IFCTHERMODYNAMICTEMPERATUREMEASURE"?', 'expected==="IFCTHERMODYNAMICTEMPERATUREMEASURE"||expected==="IFCMASSMEASURE"?').replaceAll('expected==="IFCTHERMODYNAMICTEMPERATUREMEASURE"){', 'expected==="IFCTHERMODYNAMICTEMPERATUREMEASURE"||expected==="IFCMASSMEASURE"){');
    s = duplicate(s, 'export async function provePrivateTemperatureGraph', 'export async function provePrivateAngleGraph', v => v.replaceAll('Temperature', 'Mass').replaceAll('IFCTHERMODYNAMICTEMPERATUREMEASURE', 'IFCMASSMEASURE'));
    s = one(s, '{kind:"temperature";value:string}|{kind:"identifier"', '{kind:"temperature";value:string}|{kind:"mass";value:string}|{kind:"identifier"');
    return one(s, 'if(kind==="temperature"){', 'if(kind==="mass"){if(typeof value!=="string")throw Error("ifc.scalar.input");return{kind,value:parseSignedReal(value)}}if(kind==="temperature"){');
  });
  change(resolve(io, "numeric-source.ts"), s => {
    s = s.replaceAll('|"IFCTHERMODYNAMICTEMPERATUREMEASURE"', '|"IFCTHERMODYNAMICTEMPERATUREMEASURE"|"IFCMASSMEASURE"');
    return duplicate(s, 'export async function inspectOwnedTemperature', 'export async function inspectOwnedAngle', v => v.replaceAll('Temperature', 'Mass').replaceAll('IFCTHERMODYNAMICTEMPERATUREMEASURE', 'IFCMASSMEASURE').replaceAll('temperature.source', 'mass.source'));
  });
  change(resolve(io, "name-owner.ts"), s => {
    s = one(s, 'provePrivateTemperatureGraph} from', 'provePrivateTemperatureGraph,provePrivateMassGraph} from');
    s = one(s, 'inspectOwnedTemperature,inspectOwnedMixed', 'inspectOwnedTemperature,inspectOwnedMass,inspectOwnedMixed');
    s = s.replaceAll('"count"|"normalised-ratio"|"length"|"area"|"volume"|"angle"|"temperature"', '"count"|"normalised-ratio"|"length"|"area"|"volume"|"angle"|"temperature"|"mass"');
    s = one(s, '"angle"|"thermal"|"temperature"}', '"angle"|"thermal"|"temperature"|"mass"}');
    s = one(s, 'value.value.name==="IFCTHERMODYNAMICTEMPERATUREMEASURE"?"temperature":undefined', 'value.value.name==="IFCTHERMODYNAMICTEMPERATUREMEASURE"?"temperature":value.value.name==="IFCMASSMEASURE"?"mass":undefined');
    s = one(s, 'v.kind==="thermal"?"IFCTHERMALTRANSMITTANCEMEASURE" as const:"IFCTHERMODYNAMICTEMPERATUREMEASURE" as const', 'v.kind==="thermal"?"IFCTHERMALTRANSMITTANCEMEASURE" as const:v.kind==="temperature"?"IFCTHERMODYNAMICTEMPERATUREMEASURE" as const:"IFCMASSMEASURE" as const');
    s = one(s, 'new Map<"length"|"area"|"volume"|"angle"|"temperature",', 'new Map<"length"|"area"|"volume"|"angle"|"temperature"|"mass",');
    s = one(s, '["length","area","volume","angle","temperature"] as const', '["length","area","volume","angle","temperature","mass"] as const');
    s = one(s, '}else if(kind==="temperature"){const unit=units.get("temperature")', '}else if(kind==="mass"){const unit=units.get("mass"),value=current.token===parseSignedReal(token)?token:current.token;row.value={kind:"measure",type:"IFCMASSMEASURE",value,unit:unit?{kind:"resolved",id:unit.unit,via:"project",dimension:"mass",scale10:unit.scale10}:{kind:"project"}};row.editable=false}else if(kind==="temperature"){const unit=units.get("temperature")');
    s = one(s, 'provePrivateAngleGraph:provePrivateTemperatureGraph', 'provePrivateAngleGraph:kind==="temperature"?provePrivateTemperatureGraph:provePrivateMassGraph');
    s = one(s, 'kind==="angle"||kind==="temperature"?kind==="temperature"?', 'kind==="angle"||kind==="temperature"||kind==="mass"?kind==="temperature"?');
    s = one(s, 'inspectOwnedAngle:inspectOwnedTemperature,raw=', 'inspectOwnedAngle:kind==="temperature"?inspectOwnedTemperature:inspectOwnedMass,raw=');
    s = s.replaceAll('|"IFCTHERMODYNAMICTEMPERATUREMEASURE"|"IFCNORMALISEDRATIOMEASURE"', '|"IFCTHERMODYNAMICTEMPERATUREMEASURE"|"IFCMASSMEASURE"|"IFCNORMALISEDRATIOMEASURE"');
    s = duplicate(s, 'if(expected==="IFCTHERMODYNAMICTEMPERATUREMEASURE"){const p=await', 'if(expected==="IFCPLANEANGLEMEASURE"){const p=await', v => v.replaceAll('IFCTHERMODYNAMICTEMPERATUREMEASURE', 'IFCMASSMEASURE').replaceAll('temperature', 'mass'));
    s = one(s, 'event.before.kind==="temperature"||event.after.kind==="temperature"){', 'event.before.kind==="temperature"||event.after.kind==="temperature"||event.before.kind==="mass"||event.after.kind==="mass"){');
    s = one(s, 'event.before.kind!=="temperature")||', 'event.before.kind!=="temperature"&&event.before.kind!=="mass")||');
    s = one(s, 'expected.kind==="temperature"?"IFCTHERMODYNAMICTEMPERATUREMEASURE":"IFCINTEGER"', 'expected.kind==="temperature"?"IFCTHERMODYNAMICTEMPERATUREMEASURE":expected.kind==="mass"?"IFCMASSMEASURE":"IFCINTEGER"');
    s = s.replaceAll('expected.kind==="angle"||expected.kind==="temperature"?', 'expected.kind==="angle"||expected.kind==="temperature"||expected.kind==="mass"?').replaceAll('next.kind==="angle"||next.kind==="temperature"?', 'next.kind==="angle"||next.kind==="temperature"||next.kind==="mass"?').replaceAll('next.kind==="angle"||next.kind==="temperature")', 'next.kind==="angle"||next.kind==="temperature"||next.kind==="mass")');
    s = one(s, 'next.kind==="angle"?"IFCPLANEANGLEMEASURE":"IFCTHERMODYNAMICTEMPERATUREMEASURE"', 'next.kind==="angle"?"IFCPLANEANGLEMEASURE":next.kind==="temperature"?"IFCTHERMODYNAMICTEMPERATUREMEASURE":"IFCMASSMEASURE"');
    return one(s, 'if(value.kind==="temperature")return await this.#setNumeric', 'if(value.kind==="mass")return await this.#setNumeric(revision,request,value,control);if(value.kind==="temperature")return await this.#setNumeric');
  });
  change(resolve(proto, "edition-source.ts"), s => {
    s = one(s, 'temperature=new Map<bigint,string>(),positive', 'temperature=new Map<bigint,string>(),mass=new Map<bigint,string>(),positive');
    s = one(s, 'for(const[id,change]of scalars){if(change.value.kind==="temperature")', 'for(const[id,change]of scalars){if(change.value.kind==="mass"){if(change.slot!==2||merged.get(id)?.has(change.slot))throw Error("edition.source-field");mass.set(id,parseSignedReal(change.value.value));continue}if(change.value.kind==="temperature")');
    return duplicate(s, 'for(const[id,value]of temperature)', 'edits.push(...extra);', v => v.replaceAll('temperature', 'mass').replaceAll('IFCTHERMODYNAMICTEMPERATUREMEASURE', 'IFCMASSMEASURE'));
  });
  change(resolve(root, "🔎️details/✏️edit/earlier_property_query.ts"), s => one(s, 'dimension:"length"|"area"|"volume"|"angle"|"temperature"|"temperature-celsius"', 'dimension:"length"|"area"|"volume"|"angle"|"temperature"|"temperature-celsius"|"mass"'));
  for (const name of ["edition-worker.ts", "edition.ts", "earlier-property-panel.ts"]) change(resolve(proto, name), s => {
    s = s.replaceAll('|"IFCTHERMODYNAMICTEMPERATUREMEASURE"|"IFCNORMALISEDRATIOMEASURE"', '|"IFCTHERMODYNAMICTEMPERATUREMEASURE"|"IFCMASSMEASURE"|"IFCNORMALISEDRATIOMEASURE"');
    if (name !== "earlier-property-panel.ts") s = one(s, '&&expected!=="IFCTHERMODYNAMICTEMPERATUREMEASURE"', '&&expected!=="IFCTHERMODYNAMICTEMPERATUREMEASURE"&&expected!=="IFCMASSMEASURE"');
    if (name === "edition.ts") {
      s = one(s, 'expected==="IFCTHERMODYNAMICTEMPERATUREMEASURE"?"temperature":', 'expected==="IFCTHERMODYNAMICTEMPERATUREMEASURE"?"temperature":expected==="IFCMASSMEASURE"?"mass":');
      s = one(s, 'edit.value.kind==="temperature"||', 'edit.value.kind==="temperature"||edit.value.kind==="mass"||');
    }
    if (name === "earlier-property-panel.ts") {
      s = one(s, 'dimension:"length"|"area"|"volume"|"angle"|"temperature"|"temperature-celsius"', 'dimension:"length"|"area"|"volume"|"angle"|"temperature"|"temperature-celsius"|"mass"');
      s = one(s, 'row?.value.kind==="measure"&&row.value.type==="IFCTHERMODYNAMICTEMPERATUREMEASURE"', 'row?.value.kind==="measure"&&row.value.type==="IFCMASSMEASURE"&&row.value.unit.kind==="resolved"&&row.value.unit.dimension==="mass"?"IFCMASSMEASURE":row?.value.kind==="measure"&&row.value.type==="IFCTHERMODYNAMICTEMPERATUREMEASURE"');
      s = one(s, 'row.value.unit.dimension === "temperature-celsius")', 'row.value.unit.dimension === "temperature-celsius" || row.value.unit.dimension === "mass")');
      s = one(s, 'row.value.unit.dimension === "length" ? [-18', 'row.value.unit.dimension === "mass" ? [-3,0].includes(row.value.unit.scale10) : row.value.unit.dimension === "length" ? [-18');
      s = one(s, 'row.value.unit.dimension==="temperature-celsius"?"°C":', 'row.value.unit.dimension==="temperature-celsius"?"°C":row.value.unit.dimension==="mass"?(row.value.unit.scale10===0?"kg":"g"):');
      s = one(s, 'kind!=="IFCTHERMODYNAMICTEMPERATUREMEASURE"&&', 'kind!=="IFCTHERMODYNAMICTEMPERATUREMEASURE"&&kind!=="IFCMASSMEASURE"&&');
      s = one(s, 'kind==="IFCTHERMODYNAMICTEMPERATUREMEASURE"||', 'kind==="IFCTHERMODYNAMICTEMPERATUREMEASURE"||kind==="IFCMASSMEASURE"||');
    }
    return s;
  });
  change(resolve(proto, "earlier-property-scalar-ui.ts"), s => {
    s = one(s, '{kind:"temperature";value:string}|{kind:"identifier"', '{kind:"temperature";value:string}|{kind:"mass";value:string}|{kind:"identifier"');
    s = one(s, 'type==="IFCTHERMODYNAMICTEMPERATUREMEASURE"||', 'type==="IFCTHERMODYNAMICTEMPERATUREMEASURE"||type==="IFCMASSMEASURE"||');
    return duplicate(s, ' if(type==="IFCTHERMODYNAMICTEMPERATUREMEASURE"){', '\n if(type==="IFCPLANEANGLEMEASURE"){', v => v.replaceAll('IFCTHERMODYNAMICTEMPERATUREMEASURE', 'IFCMASSMEASURE').replaceAll('temperature', 'mass'));
  });
  change(resolve(proto, "draft-replay.ts"), s => one(s, 'record.kind==="temperature"&&typeof record.value==="string"?parseScalarDraft("IFCTHERMODYNAMICTEMPERATUREMEASURE",record.value):', 'record.kind==="temperature"&&typeof record.value==="string"?parseScalarDraft("IFCTHERMODYNAMICTEMPERATUREMEASURE",record.value):record.kind==="mass"&&typeof record.value==="string"?parseScalarDraft("IFCMASSMEASURE",record.value):'));
  change(resolve(root, "🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts"), s => {
    s = s.replaceAll('|"IFCTHERMODYNAMICTEMPERATUREMEASURE"|"IFCNORMALISEDRATIOMEASURE"', '|"IFCTHERMODYNAMICTEMPERATUREMEASURE"|"IFCMASSMEASURE"|"IFCNORMALISEDRATIOMEASURE"');
    s = one(s, 'expected==="IFCTHERMODYNAMICTEMPERATUREMEASURE")throw', 'expected==="IFCTHERMODYNAMICTEMPERATUREMEASURE"||expected==="IFCMASSMEASURE")throw');
    return one(s, 'value.kind==="temperature")throw', 'value.kind==="temperature"||value.kind==="mass")throw');
  });
  return updates;
}
export function register() { const updates = massUpdates(); plugin({ name: "ifc4-mass-ticket", setup(build) { for (const [path, contents] of updates) build.onLoad({ filter: new RegExp("^" + path.replace(/[.*+?^${}()|[\]\\]/g, "\\$&") + "$") }, () => ({ contents, loader: "ts", resolveDir: dirname(path) })); } }); }
