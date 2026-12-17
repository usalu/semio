//! 🛂️ Exact owner and frontier admission for the cold-map fixture.

type RecordValue=Record<string,unknown>;
const record=(value:unknown):RecordValue|undefined=>value!==null&&typeof value==="object"&&!Array.isArray(value)?value as RecordValue:undefined;
const positive=(value:unknown):boolean=>typeof value==="number"&&Number.isSafeInteger(value)&&value>0;
const hex=(value:unknown):boolean=>typeof value==="string"&&/^[a-f0-9]{64}$/u.test(value);

/** 🪪️ Admits only the exact fixture owner, receipt and source frontier. */
export function admitColdMapFixtureV1(candidate:unknown,owner:unknown):boolean{
 const c=record(candidate),o=record(owner);if(!c||!o||c.schema!=="semio.gis.component-cold-map-patch/v1"||o.schema!==c.schema)return false;
 const cp=record(c.package),op=record(o.package),ca=record(c.app),oa=record(o.app),cr=record(c.receipt),or=record(o.receipt),cf=record(c.authority),of=record(o.authority),cd=record(c.document),od=record(o.document);
 if(!cp||!op||!ca||!oa||!cr||!or||!cf||!of||!cd||!od)return false;
 if(cp.pluginId!=="gis"||cp.packageId!=="semio:gis"||cp.cargoPackage!=="semio-hub-gis-component"||cp.componentFile!=="semio_hub_gis_component.wasm")return false;
 if(ca.id!=="s.gis.gismap@1/*#editor"||ca.actionId!=="patchPositions"||c.surface!=="1:gis2d.play.composite")return false;
 if(!["pluginId","packageId","cargoPackage","componentFile"].every(key=>cp[key]===op[key])||!["id","modeId","windowKindId","windowInstanceId","actionId"].every(key=>ca[key]===oa[key])||c.surface!==o.surface||cd.id!==od.id||typeof cd.id!=="string"||cd.id.length===0)return false;
 if(!["componentSha256","descriptorSha256"].every(key=>hex(cr[key])&&cr[key]===or[key]))return false;
 if(!["activationGeneration","requestSequence","transferGeneration","headEditOrdinal","lastCommitSeq"].every(key=>positive(cf[key])&&cf[key]===of[key]))return false;
 return typeof cf.headEditId==="string"&&cf.headEditId.length>0&&cf.headEditId===of.headEditId&&hex(cf.chainSha256)&&cf.chainSha256===of.chainSha256;
}
