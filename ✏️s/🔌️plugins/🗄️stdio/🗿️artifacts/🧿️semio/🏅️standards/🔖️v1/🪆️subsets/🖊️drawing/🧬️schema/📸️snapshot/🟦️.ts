/** 🖊️ Exact owned drawing variants, native geometry words and genuine image octets. */
import {parseSemioPoint2,parseSemioPoint3,parseSemioQuaternion,parseSemioTransform,parseSemioRgba,type SemioPoint2,type SemioPoint3,type SemioQuaternion,type SemioTransform,type SemioRgba} from "../../../✉️base/🧬️schema/🧮️geometry/🟦️.ts";
import { type Binary64, type Binary32 } from "@semio-tech/framework/value/ieee754";
import { parseBinary64, parseBinary32 } from "@semio-tech/framework/value/ieee754";
export {parseSemioPoint2,parseSemioPoint3 as parsePoint3,parseSemioQuaternion as parseQuaternion,parseSemioTransform as parseTransform,parseSemioRgba as parseRgba};
export type {SemioPoint2,SemioPoint3 as Point3,SemioQuaternion as Quaternion,SemioTransform as Transform,SemioRgba as Rgba};
export type PathSegment={kind:"moveTo";to:SemioPoint2}|{kind:"lineTo";to:SemioPoint2}|{kind:"cubicTo";c1:SemioPoint2;c2:SemioPoint2;to:SemioPoint2}|{kind:"quadTo";c:SemioPoint2;to:SemioPoint2}|{kind:"arcTo";rx:Binary64;ry:Binary64;xRotation:Binary64;largeArc:boolean;sweep:boolean;to:SemioPoint2}|{kind:"close"};
export type DrawingSourceTextMetadata={family?:string;size?:number|string;transform?:[number,number,number,number,number,number]};
export type DrawNode={kind:"path";segments:PathSegment[];style?:string}|{kind:"text";value:string;at:SemioPoint2;style?:string;metadata?:DrawingSourceTextMetadata}|{kind:"group";transform:SemioTransform;children:DrawNode[]}|{kind:"image";at:SemioPoint2;width:Binary64;height:Binary64;mime:string;bytes:Uint8Array};
export type DrawLineCap="butt"|"round"|"square";
export type DrawLineJoin="miter"|"round"|"bevel";
export type DrawFillRule="nonzero"|"evenodd";
export type DrawPaintPoint={x:number;y:number};
export type DrawPaintSegment={kind:"moveTo"|"lineTo";to:DrawPaintPoint}|{kind:"cubicTo";c1:DrawPaintPoint;c2:DrawPaintPoint;to:DrawPaintPoint}|{kind:"quadTo";c:DrawPaintPoint;to:DrawPaintPoint}|{kind:"arcTo";rx:number;ry:number;xRotation:number;largeArc:boolean;sweep:boolean;to:DrawPaintPoint}|{kind:"close"};
export type DrawGradientStop={offset:number;color:{r:number;g:number;b:number;a:number}};
export type DrawGradient={kind:"linear"|"radial";start:DrawPaintPoint;end:DrawPaintPoint;radius:number;stops:DrawGradientStop[];transform?:{a:number;b:number;c:number;d:number;e:number;f:number}};
/** 🖌️ Paint beyond solid colours and width, carried as plain JSON numbers exactly as its stored JSON value. */
export type DrawPaint={gradient?:DrawGradient;cap?:DrawLineCap;join?:DrawLineJoin;miterLimit?:number;fillRule?:DrawFillRule;dash?:number[];clip?:DrawPaintSegment[]};
export interface DrawStyle{name:string;fill?:SemioRgba;stroke?:SemioRgba;strokeWidth?:Binary64;opacity?:Binary32;paint?:DrawPaint}
export interface DrawLayer{id:string;name:string;visible:boolean;root:DrawNode}
export interface DrawCanvas{width:Binary64;height:Binary64;background?:SemioRgba}
export interface SemioDrawingSnapshot{schema:string;canvas:DrawCanvas;styles:DrawStyle[];layers:DrawLayer[]}
//#region 🚪️Parsers
/** 🚪️ Refusal of one instance position, the shape every `parse<Export>` below rejects with. */
export class stdioSemioV1DrawingSnapshotGuardRefusal extends Error {
  readonly at: string;readonly why: string;
  constructor(at: string, why: string) {
    super(`${at}: ${why}`);
    this.at = at;
    this.why = why;
  }
}

const stdioSemioV1DrawingSnapshotGuardReject = (at: string, why: string): never => {
  throw new stdioSemioV1DrawingSnapshotGuardRefusal(at, why);
};

type stdioSemioV1DrawingSnapshotGuardTextBounds = { readonly minLength?: number; readonly maxLength?: number; readonly pattern?: string };
type stdioSemioV1DrawingSnapshotGuardRangeBounds = { readonly minimum?: number; readonly maximum?: number };
type stdioSemioV1DrawingSnapshotGuardSizeBounds = { readonly minItems?: number; readonly maxItems?: number };

export const stdioSemioV1DrawingSnapshotGuardObject = (value: unknown, at: string): Readonly<Record<string, unknown>> =>
  value !== null && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : stdioSemioV1DrawingSnapshotGuardReject(at, "value is not an object");
export const stdioSemioV1DrawingSnapshotGuardClosed = (row: Readonly<Record<string, unknown>>, at: string, keys: readonly string[]): Readonly<Record<string, unknown>> => {
  for (const key of Object.keys(row)) if (!keys.includes(key)) stdioSemioV1DrawingSnapshotGuardReject(`${at}.${key}`, "unknown property");
  return row;
};
export const stdioSemioV1DrawingSnapshotGuardArray = (value: unknown, at: string, bounds: stdioSemioV1DrawingSnapshotGuardSizeBounds = {}): readonly unknown[] => {
  if (!Array.isArray(value)) return stdioSemioV1DrawingSnapshotGuardReject(at, "value is not an array");
  if (bounds.minItems !== undefined && value.length < bounds.minItems) stdioSemioV1DrawingSnapshotGuardReject(at, `array has fewer than ${bounds.minItems} items`);
  if (bounds.maxItems !== undefined && value.length > bounds.maxItems) stdioSemioV1DrawingSnapshotGuardReject(at, `array has more than ${bounds.maxItems} items`);
  return value;
};
export const stdioSemioV1DrawingSnapshotGuardString = (value: unknown, at: string, bounds: stdioSemioV1DrawingSnapshotGuardTextBounds = {}): string => {
  if (typeof value !== "string") return stdioSemioV1DrawingSnapshotGuardReject(at, "value is not a string");
  let length = 0;
  if (bounds.minLength !== undefined || bounds.maxLength !== undefined) for (const _ of value) length++;
  if (bounds.minLength !== undefined && length < bounds.minLength) stdioSemioV1DrawingSnapshotGuardReject(at, `string is shorter than ${bounds.minLength}`);
  if (bounds.maxLength !== undefined && length > bounds.maxLength) stdioSemioV1DrawingSnapshotGuardReject(at, `string is longer than ${bounds.maxLength}`);
  if (bounds.pattern !== undefined && !new RegExp(bounds.pattern, "u").test(value)) stdioSemioV1DrawingSnapshotGuardReject(at, `string does not match ${bounds.pattern}`);
  return value;
};
export const stdioSemioV1DrawingSnapshotGuardBoolean = (value: unknown, at: string): boolean => (typeof value === "boolean" ? value : stdioSemioV1DrawingSnapshotGuardReject(at, "value is not a boolean"));
export const stdioSemioV1DrawingSnapshotGuardNumber = (value: unknown, at: string, bounds: stdioSemioV1DrawingSnapshotGuardRangeBounds = {}): number => {
  if (typeof value !== "number" || !Number.isFinite(value)) return stdioSemioV1DrawingSnapshotGuardReject(at, "value is not a finite number");
  if (bounds.minimum !== undefined && value < bounds.minimum) stdioSemioV1DrawingSnapshotGuardReject(at, `number is below ${bounds.minimum}`);
  if (bounds.maximum !== undefined && value > bounds.maximum) stdioSemioV1DrawingSnapshotGuardReject(at, `number is above ${bounds.maximum}`);
  return value;
};
export const stdioSemioV1DrawingSnapshotGuardInteger = (value: unknown, at: string, bounds: stdioSemioV1DrawingSnapshotGuardRangeBounds = {}): number =>
  Number.isSafeInteger(value) ? stdioSemioV1DrawingSnapshotGuardNumber(value, at, bounds) : stdioSemioV1DrawingSnapshotGuardReject(at, "value is not an integer");
export const stdioSemioV1DrawingSnapshotGuardMember = <T extends string>(value: unknown, at: string, members: readonly T[]): T =>
  members.includes(value as T) ? (value as T) : stdioSemioV1DrawingSnapshotGuardReject(at, `value is not one of ${members.join(", ")}`);
export const stdioSemioV1DrawingSnapshotGuardConstant = <T extends string | number | boolean>(value: unknown, at: string, expected: T): T =>
  value === expected ? expected : stdioSemioV1DrawingSnapshotGuardReject(at, `value is not ${String(expected)}`);
//#endregion 🚪️Parsers


/** 🔎️ Exact variants retain only their own declared fields. */
function exactFields(record:Readonly<Record<string,unknown>>,at:string,allowed:readonly string[]):void{for(const key in record){if(Object.hasOwn(record,key)&&!allowed.includes(key))throw new stdioSemioV1DrawingSnapshotGuardRefusal(at+"."+key,"field does not belong to this variant");}}
const segmentFields:Readonly<Record<string,readonly string[]>>={moveTo:["kind","to"],lineTo:["kind","to"],cubicTo:["kind","c1","c2","to"],quadTo:["kind","c","to"],arcTo:["kind","rx","ry","xRotation","largeArc","sweep","to"],close:["kind"]};
const nodeFields:Readonly<Record<string,readonly string[]>>={path:["kind","segments","style"],text:["kind","value","at","style","metadata"],image:["kind","at","width","height","mime","bytes"],group:["kind","transform","children"]};
/** 🧩️ Parse each path command's required fields through its real discriminated variant. */
export function parsePathSegment(value:unknown,at="$"):PathSegment{const r=stdioSemioV1DrawingSnapshotGuardObject(value,at),kind=stdioSemioV1DrawingSnapshotGuardString(r.kind,at+".kind");exactFields(r,at,Object.hasOwn(segmentFields,kind)?segmentFields[kind]!:[]);switch(kind){case"moveTo":case"lineTo":return{kind,to:parseSemioPoint2(r.to,at+".to")};case"cubicTo":return{kind,c1:parseSemioPoint2(r.c1,at+".c1"),c2:parseSemioPoint2(r.c2,at+".c2"),to:parseSemioPoint2(r.to,at+".to")};case"quadTo":return{kind,c:parseSemioPoint2(r.c,at+".c"),to:parseSemioPoint2(r.to,at+".to")};case"arcTo":return{kind,rx:parseBinary64(r.rx),ry:parseBinary64(r.ry),xRotation:parseBinary64(r.xRotation),largeArc:stdioSemioV1DrawingSnapshotGuardBoolean(r.largeArc,at+".largeArc"),sweep:stdioSemioV1DrawingSnapshotGuardBoolean(r.sweep,at+".sweep"),to:parseSemioPoint2(r.to,at+".to")};case"close":return{kind};default:throw new stdioSemioV1DrawingSnapshotGuardRefusal(at,"unknown path command");}}
function sourceText(value:unknown,at:string):string{const text=stdioSemioV1DrawingSnapshotGuardString(value,at);let bytes=0;for(const character of text){const scalar=character.codePointAt(0)!;bytes+=scalar<128?1:scalar<2048?2:scalar<65536?3:4;if(bytes>4096)return stdioSemioV1DrawingSnapshotGuardReject(at,"invalid source typography");}if(!/[^ \t\n\r]/u.test(text)||/[\u0000-\u0008\u000b\u000c\u000e-\u001f\ufffe\uffff]|[\ud800-\udfff]/u.test(text))return stdioSemioV1DrawingSnapshotGuardReject(at,"invalid source typography");return text;}
export function parseDrawingSourceTextMetadata(value:unknown,at="$"):DrawingSourceTextMetadata{const r=stdioSemioV1DrawingSnapshotGuardClosed(stdioSemioV1DrawingSnapshotGuardObject(value,at),at,["family","size","transform"]);const family=r.family===undefined?undefined:sourceText(r.family,at+".family");const size=r.size===undefined?undefined:typeof r.size==="string"?sourceText(r.size,at+".size"):stdioSemioV1DrawingSnapshotGuardNumber(r.size,at+".size",{minimum:0});let transform:DrawingSourceTextMetadata["transform"];if(r.transform!==undefined){const a=stdioSemioV1DrawingSnapshotGuardArray(r.transform,at+".transform",{minItems:6,maxItems:6});transform=a.map((v,i)=>stdioSemioV1DrawingSnapshotGuardNumber(v,at+".transform["+i+"]")) as DrawingSourceTextMetadata["transform"]; }return{family,size,transform};}
/** 🌳️ Parse a deep drawing tree iteratively and reject cycles without flattening variants. */
export function parseDrawNode(value:unknown,at="$"):DrawNode{type Task={value:unknown;at:string;out:DrawNode[];exit?:object};const result:DrawNode[]=[],pending:Task[]=[{value,at,out:result}],active=new Set<object>();while(pending.length){const t=pending.pop()!;if(t.exit){active.delete(t.exit);continue;}const r=stdioSemioV1DrawingSnapshotGuardObject(t.value,t.at);if(active.has(r))throw new stdioSemioV1DrawingSnapshotGuardRefusal(t.at,"cyclic drawing tree");const kind=stdioSemioV1DrawingSnapshotGuardString(r.kind,t.at+".kind");exactFields(r,t.at,Object.hasOwn(nodeFields,kind)?nodeFields[kind]!:[]);switch(kind){case"path":t.out.push({kind,segments:stdioSemioV1DrawingSnapshotGuardArray(r.segments,t.at+".segments").map((v,i)=>parsePathSegment(v,t.at+".segments["+i+"]")),style:r.style===undefined?undefined:stdioSemioV1DrawingSnapshotGuardString(r.style,t.at+".style")});break;case"text":t.out.push({kind,value:stdioSemioV1DrawingSnapshotGuardString(r.value,t.at+".value"),at:parseSemioPoint2(r.at,t.at+".at"),style:r.style===undefined?undefined:stdioSemioV1DrawingSnapshotGuardString(r.style,t.at+".style"),metadata:r.metadata===undefined?undefined:parseDrawingSourceTextMetadata(r.metadata,t.at+".metadata")});break;case"group":{const children:DrawNode[]=[],source=r.children===undefined?[]:stdioSemioV1DrawingSnapshotGuardArray(r.children,t.at+".children");t.out.push({kind,transform:parseSemioTransform(r.transform,t.at+".transform"),children});active.add(r);pending.push({value:null,at:t.at,out:t.out,exit:r});for(let i=source.length-1;i>=0;i--)pending.push({value:source[i],at:t.at+".children["+i+"]",out:children});break;}case"image":if(!(r.bytes instanceof Uint8Array))throw new stdioSemioV1DrawingSnapshotGuardRefusal(t.at+".bytes","owned octets required");t.out.push({kind,at:parseSemioPoint2(r.at,t.at+".at"),width:parseBinary64(r.width),height:parseBinary64(r.height),mime:stdioSemioV1DrawingSnapshotGuardString(r.mime,t.at+".mime"),bytes:r.bytes.slice()});break;default:throw new stdioSemioV1DrawingSnapshotGuardRefusal(t.at,"unknown drawing node");}}return result[0]!;}
export function parseDrawStyle(value:unknown,at="$"):DrawStyle{const r=stdioSemioV1DrawingSnapshotGuardObject(value,at);exactFields(r,at,["name","fill","stroke","strokeWidth","opacity","paint"]);return{paint:r.paint===undefined?undefined:parseDrawPaint(r.paint,at+".paint"),name:stdioSemioV1DrawingSnapshotGuardString(r.name,at+".name"),fill:r.fill===undefined?undefined:parseSemioRgba(r.fill),stroke:r.stroke===undefined?undefined:parseSemioRgba(r.stroke),strokeWidth:r.strokeWidth===undefined?undefined:parseBinary64(r.strokeWidth),opacity:r.opacity===undefined?undefined:parseBinary32(r.opacity)};}
/** 🖌️ Parses a paint, refusing fields the model does not declare. */
export function parseDrawPaint(value:unknown,at="$"):DrawPaint{
  const number=(v:unknown,where:string)=>stdioSemioV1DrawingSnapshotGuardNumber(v,where),object=(v:unknown,where:string,keys:readonly string[])=>stdioSemioV1DrawingSnapshotGuardClosed(stdioSemioV1DrawingSnapshotGuardObject(v,where),where,keys),list=(v:unknown,where:string)=>stdioSemioV1DrawingSnapshotGuardArray(v,where);
  const point=(v:unknown,where:string)=>{const r=object(v,where,["x","y"]);return{x:number(r.x,where+".x"),y:number(r.y,where+".y")};};
  const channels=(v:unknown,where:string)=>{const r=object(v,where,["r","g","b","a"]);return{r:number(r.r,where+".r"),g:number(r.g,where+".g"),b:number(r.b,where+".b"),a:number(r.a,where+".a")};};
  const segment=(v:unknown,where:string):DrawPaintSegment=>{const r=stdioSemioV1DrawingSnapshotGuardObject(v,where),kind=stdioSemioV1DrawingSnapshotGuardMember(r.kind,where+".kind",["moveTo","lineTo","cubicTo","quadTo","arcTo","close"] as const);exactFields(r,where,segmentFields[kind]!);switch(kind){case"moveTo":case"lineTo":return{kind,to:point(r.to,where+".to")};case"cubicTo":return{kind,c1:point(r.c1,where+".c1"),c2:point(r.c2,where+".c2"),to:point(r.to,where+".to")};case"quadTo":return{kind,c:point(r.c,where+".c"),to:point(r.to,where+".to")};case"arcTo":return{kind,rx:number(r.rx,where+".rx"),ry:number(r.ry,where+".ry"),xRotation:number(r.xRotation,where+".xRotation"),largeArc:stdioSemioV1DrawingSnapshotGuardBoolean(r.largeArc,where+".largeArc"),sweep:stdioSemioV1DrawingSnapshotGuardBoolean(r.sweep,where+".sweep"),to:point(r.to,where+".to")};default:return{kind};}};
  const gradient=(v:unknown,where:string):DrawGradient=>{const r=object(v,where,["kind","start","end","radius","stops","transform"]),m=r.transform===undefined?undefined:object(r.transform,where+".transform",["a","b","c","d","e","f"]);return{kind:stdioSemioV1DrawingSnapshotGuardMember(r.kind,where+".kind",["linear","radial"] as const),start:point(r.start,where+".start"),end:point(r.end,where+".end"),radius:number(r.radius,where+".radius"),stops:r.stops===undefined?[]:list(r.stops,where+".stops").map((stop,i)=>{const s=object(stop,where+".stops["+i+"]",["offset","color"]);return{offset:number(s.offset,where+".offset"),color:channels(s.color,where+".color")};}),...(m===undefined?{}:{transform:{a:number(m.a,where),b:number(m.b,where),c:number(m.c,where),d:number(m.d,where),e:number(m.e,where),f:number(m.f,where)}})};};
  const r=object(value,at,["gradient","cap","join","miterLimit","fillRule","dash","clip"]);
  return{...(r.gradient===undefined?{}:{gradient:gradient(r.gradient,at+".gradient")}),...(r.cap===undefined?{}:{cap:stdioSemioV1DrawingSnapshotGuardMember(r.cap,at+".cap",["butt","round","square"] as const)}),...(r.join===undefined?{}:{join:stdioSemioV1DrawingSnapshotGuardMember(r.join,at+".join",["miter","round","bevel"] as const)}),...(r.miterLimit===undefined?{}:{miterLimit:number(r.miterLimit,at+".miterLimit")}),...(r.fillRule===undefined?{}:{fillRule:stdioSemioV1DrawingSnapshotGuardMember(r.fillRule,at+".fillRule",["nonzero","evenodd"] as const)}),...(r.dash===undefined?{}:{dash:list(r.dash,at+".dash").map((d,i)=>number(d,at+".dash["+i+"]"))}),...(r.clip===undefined?{}:{clip:list(r.clip,at+".clip").map((s,i)=>segment(s,at+".clip["+i+"]"))})};
}
export function parseDrawCanvas(value:unknown,at="$"):DrawCanvas{const r=stdioSemioV1DrawingSnapshotGuardObject(value,at);exactFields(r,at,["width","height","background"]);return{width:parseBinary64(r.width),height:parseBinary64(r.height),background:r.background===undefined?undefined:parseSemioRgba(r.background)};}
export function parseDrawLayer(value: unknown, at = "$"): DrawLayer {
  const row = stdioSemioV1DrawingSnapshotGuardClosed(stdioSemioV1DrawingSnapshotGuardObject(value, at), at, ["id", "name", "visible", "root"]);
  return {
    id: stdioSemioV1DrawingSnapshotGuardString(row["id"], `${at}.id`),
    name: stdioSemioV1DrawingSnapshotGuardString(row["name"], `${at}.name`),
    visible: stdioSemioV1DrawingSnapshotGuardBoolean(row["visible"], `${at}.visible`),
    root: parseDrawNode(row["root"], `${at}.root`),
  };
}
export function parseSemioDrawingSnapshot(value: unknown, at = "$"): SemioDrawingSnapshot {
  const row = stdioSemioV1DrawingSnapshotGuardClosed(stdioSemioV1DrawingSnapshotGuardObject(value, at), at, ["schema", "canvas", "styles", "layers"]);
  return {
    schema: stdioSemioV1DrawingSnapshotGuardString(row["schema"], `${at}.schema`),
    canvas: parseDrawCanvas(row["canvas"], `${at}.canvas`),
    styles: row["styles"] === undefined ? [] : stdioSemioV1DrawingSnapshotGuardArray(row["styles"], `${at}.styles`).map((item, index) => parseDrawStyle(item, `${at}.styles[${index}]`)),
    layers: row["layers"] === undefined ? [] : stdioSemioV1DrawingSnapshotGuardArray(row["layers"], `${at}.layers`).map((item, index) => parseDrawLayer(item, `${at}.layers[${index}]`)),
  };
}

export {withCanvasSize} from "./🖼️canvas/🟦️.ts";
