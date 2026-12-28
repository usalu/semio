/** 📜️ A language-neutral PDF page program: operators with operands plus the resources they name; twin of `🦀️.rs`. */
import type {PathGeometrySegment} from "../../../../../../../../../🧬️schema/🟦️.ts";
export type PdfMatrix=[number,number,number,number,number,number];
export type PdfBox=[number,number,number,number];
export type PdfArg=number|string|PdfArg[];
export interface PdfOperator {op:string;args?:PdfArg[]}
/** 🧮️ The `kind` of an array of one-output functions. */
export const FUNCTION_ARRAY=5;
export interface PdfFunction {kind:number;domain?:number[];range?:number[];c0?:number[];c1?:number[];n?:number;size?:number[];bits?:number;encode?:number[];decode?:number[];samples?:number[];functions?:PdfFunction[];bounds?:number[]}
export interface PdfSpace {family:string;components?:number;base?:PdfSpace;hival?:number;lookup?:number[];alternate?:PdfSpace;tint?:PdfFunction;range?:number[]}
export interface PdfShade {kind:number;colorSpace:PdfSpace;coords:number[];domain?:number[];function?:PdfFunction;extend?:[boolean,boolean];bbox?:PdfBox}
export interface PdfTile {kind:number;shading?:string;matrix?:PdfMatrix}
export interface PdfState {fillAlpha?:number;strokeAlpha?:number;blendMode?:string[];lineWidth?:number;lineCap?:number;lineJoin?:number;miterLimit?:number;dash?:[number[],number];softMask?:boolean;overprint?:boolean;font?:[string,number];intent?:string;flatness?:number;smoothness?:number;strokeAdjust?:boolean;alphaIsShape?:boolean;textKnockout?:boolean;transfer?:string;halftone?:string;blackGeneration?:string;undercolorRemoval?:string}
export interface PdfRaster {width:number;height:number;bits?:number;colorSpace?:PdfSpace;imageMask?:boolean;decode?:number[];data?:number[]|Uint8Array;encoding?:string;softMask?:string;mask?:string;colorKey?:number[];matte?:boolean;ocg?:string}
export interface PdfForm {matrix?:PdfMatrix;bbox:PdfBox;operators:PdfOperator[];ocg?:string;transparency?:boolean;isolated?:boolean;knockout?:boolean}
export interface PdfGlyph {width:number;text?:string;space?:boolean;outline?:PathGeometrySegment[]}
export interface PdfFace {type3?:boolean;vertical?:boolean;glyphs:Record<string,PdfGlyph>}
export interface PdfLayerGroup {name:string;visible:boolean}
export interface PdfProperty {ocg?:string;membership?:boolean}
export interface PdfResources {colorSpaces?:Record<string,PdfSpace>;extGStates?:Record<string,PdfState>;shadings?:Record<string,PdfShade>;patterns?:Record<string,PdfTile>;images?:Record<string,PdfRaster>;forms?:Record<string,PdfForm>;fonts?:Record<string,PdfFace>;properties?:Record<string,PdfProperty>;ocgs?:Record<string,PdfLayerGroup>}
export interface PdfPageGroup {isolated?:boolean;knockout?:boolean}
export interface PdfPageProgram {group?:PdfPageGroup;pages?:number;page?:number;encrypted?:boolean;title?:string;mediaBox?:PdfBox;cropBox?:PdfBox;rotate?:number;userUnit?:number;annotations?:number;operators:PdfOperator[];resources?:PdfResources}
/** 🚫️ Why a PDF is refused as a whole. */
export type PdfRefusalKind="encrypted"|"unreadable"|"page-out-of-range"|"page-box"|"too-many-operators"|"too-many-layers"|"too-many-segments"|"cancelled"|"unavailable";
export class PdfRefusal extends Error {
  readonly code:string;
  constructor(readonly kind:PdfRefusalKind){super(`drawing.import.pdf-${kind}`);this.code=`drawing.import.pdf-${kind}`;}
}
