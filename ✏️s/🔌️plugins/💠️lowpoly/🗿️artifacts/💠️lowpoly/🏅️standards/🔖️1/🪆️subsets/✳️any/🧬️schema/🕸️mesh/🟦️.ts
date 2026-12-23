/** 🕸️ Complete managed halfedge topology and rich surface channels remain typed owned fields. */
import type{Binary32} from "@semio-tech/framework/value/ieee754";
import type{IntrinsicValue}from"@semio-tech/framework/value/schema/intrinsic";
import{parseIntrinsicValue}from"@semio-tech/framework/value/schema/intrinsic";
import {parseBinary32} from "@semio-tech/framework/value/ieee754";
import{parseSchemaRecord}from"@semio-tech/framework/schema/record";
export interface LowpolyMeshState{vertices:LowpolyMeshVertex[];halfedges:LowpolyMeshHalfedge[];faces:LowpolyMeshFace[];uvSeams:number[];attributes:LowpolyMeshAttribute[];materials:LowpolyMeshMaterial[];textures:LowpolyMeshTexture[]}
export interface LowpolyMeshVertex{position:[Binary32,Binary32,Binary32];normal:[Binary32,Binary32,Binary32]|null;halfedge:number|null}
export interface LowpolyMeshHalfedge{vertex:number;twin:number|null;next:number;face:number|null;uv:[Binary32,Binary32]}
export interface LowpolyMeshFace{halfedge:number;smooth:boolean;flipped:boolean}
export interface LowpolyMeshAttribute{name:string;domain:"vertex"|"corner"|"face"|"edge";semantic:"normal"|"uv"|"color"|"material"|"custom";interpolation:"linear"|"nearest"|"constant";values:IntrinsicValue[];indices:number[]|null}
export interface LowpolyMeshMaterial{name:string;value:IntrinsicValue}
export interface LowpolyMeshTexture{name:string;mime:string;bytes:Uint8Array}
export interface LowpolyMeshVertexRun{start:number;values:LowpolyMeshVertex[]}
export interface LowpolyMeshHalfedgeRun{start:number;values:LowpolyMeshHalfedge[]}
export interface LowpolyMeshFaceRun{start:number;values:LowpolyMeshFace[]}
export interface LowpolyMeshDelta{vertices:LowpolyMeshVertexRun[];vertexCount:number|null;halfedges:LowpolyMeshHalfedgeRun[];halfedgeCount:number|null;faces:LowpolyMeshFaceRun[];faceCount:number|null;uvSeams:number[]|null;attributes:LowpolyMeshAttribute[];removedAttributes:string[];materials:LowpolyMeshMaterial[]|null;textures:LowpolyMeshTexture[]|null}
function array(value:unknown):unknown[]{if(!Array.isArray(value))throw Error("Lowpoly mesh requires an ordered collection");return value;}
function text(value:unknown):string{if(typeof value!=="string")throw Error("Lowpoly mesh requires literal text");return value;}
function flag(value:unknown):boolean{if(typeof value!=="boolean")throw Error("Lowpoly mesh requires boolean");return value;}
function index(value:unknown):number{if(typeof value!=="number"||!Number.isInteger(value)||value<0||value>0xffffffff)throw Error("Lowpoly mesh index exceeds UInt32");return value;}
function optionalIndex(value:unknown):number|null{return value===null?null:index(value);}
function vector(value:unknown,size:number):Binary32[]{const words=array(value);if(words.length!==size)throw Error("Lowpoly mesh vector width");return words.map(parseBinary32);}
function member<T extends string>(value:unknown,allowed:readonly T[]):T{if(!allowed.includes(value as T))throw Error("Lowpoly mesh channel enum");return value as T;}
function named<T extends{name:string}>(values:T[]):T[]{const names=new Set<string>();for(const value of values){if(names.has(value.name))throw Error("Lowpoly mesh named ownership must be unique");names.add(value.name);}return values;}
/** 🛂️ Admits one named attribute channel. */
export function parseLowpolyMeshAttribute(value:unknown):LowpolyMeshAttribute{const row=parseSchemaRecord(value,["name","domain","semantic","interpolation","values","indices"]);return{name:text(row.name),domain:member(row.domain,["vertex","corner","face","edge"]),semantic:member(row.semantic,["normal","uv","color","material","custom"]),interpolation:member(row.interpolation,["linear","nearest","constant"]),values:array(row.values).map(parseIntrinsicValue),indices:row.indices===null?null:array(row.indices).map(index)}}
/** 🛂️ Admits one sparse mesh change; its elements are read like the elements of a complete mesh. */
export function parseLowpolyMeshDelta(value:unknown):LowpolyMeshDelta{
 const row=parseSchemaRecord(value,["vertices","vertexCount","halfedges","halfedgeCount","faces","faceCount","uvSeams","attributes","removedAttributes","materials","textures"]);
 const whole=(part:Partial<LowpolyMeshState>)=>parseLowpolyMeshState({vertices:[],halfedges:[],faces:[],uvSeams:[],attributes:[],materials:[],textures:[],...part});
 const runs=<K extends"vertices"|"halfedges"|"faces">(list:unknown,key:K)=>array(list).map(value=>{const run=parseSchemaRecord(value,["start","values"]);return{start:index(run.start),values:whole({[key]:array(run.values)})[key]}});
 return{
  vertices:runs(row.vertices,"vertices"),vertexCount:optionalIndex(row.vertexCount),
  halfedges:runs(row.halfedges,"halfedges"),halfedgeCount:optionalIndex(row.halfedgeCount),
  faces:runs(row.faces,"faces"),faceCount:optionalIndex(row.faceCount),
  uvSeams:row.uvSeams===null?null:array(row.uvSeams).map(index),
  attributes:array(row.attributes).map(parseLowpolyMeshAttribute),
  removedAttributes:array(row.removedAttributes).map(text),
  materials:row.materials===null?null:whole({materials:array(row.materials) as LowpolyMeshMaterial[]}).materials,
  textures:row.textures===null?null:whole({textures:array(row.textures) as LowpolyMeshTexture[]}).textures,
 };
}
/** 🛂️ Preserve complete editable topology without inferring a mesh from source text. */
export function parseLowpolyMeshState(value:unknown):LowpolyMeshState{
 const root=parseSchemaRecord(value,["vertices","halfedges","faces","uvSeams","attributes","materials","textures"]);
 return{
  vertices:array(root.vertices).map(value=>{const row=parseSchemaRecord(value,["position","normal","halfedge"]);return{position:vector(row.position,3)as[Binary32,Binary32,Binary32],normal:row.normal===null?null:vector(row.normal,3)as[Binary32,Binary32,Binary32],halfedge:optionalIndex(row.halfedge)}}),
  halfedges:array(root.halfedges).map(value=>{const row=parseSchemaRecord(value,["vertex","twin","next","face","uv"]);return{vertex:index(row.vertex),twin:optionalIndex(row.twin),next:index(row.next),face:optionalIndex(row.face),uv:vector(row.uv,2)as[Binary32,Binary32]}}),
  faces:array(root.faces).map(value=>{const row=parseSchemaRecord(value,["halfedge","smooth","flipped"]);return{halfedge:index(row.halfedge),smooth:flag(row.smooth),flipped:flag(row.flipped)}}),
  uvSeams:(()=>{const seams=array(root.uvSeams).map(index);if(new Set(seams).size!==seams.length)throw Error("Lowpoly mesh seam identity must be unique");return seams;})(),
  attributes:named(array(root.attributes).map(parseLowpolyMeshAttribute)),
  materials:named(array(root.materials).map(value=>{const row=parseSchemaRecord(value,["name","value"]);return{name:text(row.name),value:parseIntrinsicValue(row.value)}})),
  textures:named(array(root.textures).map(value=>{const row=parseSchemaRecord(value,["name","mime","bytes"]);if(!(row.bytes instanceof Uint8Array))throw Error("Lowpoly texture requires owned octets");return{name:text(row.name),mime:text(row.mime),bytes:row.bytes.slice()}})),
 };
}

