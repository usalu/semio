/** 🗜️ The declared memory law of the packed owner rows.
 * @see ./🧬️schema/🔣️.json */
export type PackedRowLawV1=Readonly<{version:1;syntheticOwners:number;rowsPerOwner:number;sharedRows:number;maximumHeapBytesPerRow:number;maximumObjectsPerThousandRows:number;minimumObjectShrinkFactor:number}>;
export const PACKED_ROW_LAW_V1:PackedRowLawV1;
/** 🗜️ A row store that never clears: numbers are stable for the life of the process. */
export type PackedRowStoreV1=Readonly<{
 /** 🗜️ The number of a row; equal rows are one number. */
 put(kind:string,path:string,fact:unknown):number;
 /** 🗜️ A fresh row made from the columns, nested analysis rows fresh too. */
 unpack(id:number):unknown;
 /** 🗜️ The live instance of a row, made from the columns when no reader holds one (weakly kept, so equal rows are one object while anyone holds it). */
 row(id:number):unknown;
 kindOf(id:number):string|undefined;
 pathOf(id:number):string|undefined;
 size():number;
 stats():Readonly<{rows:number;strings:number;characters:number;bytes:number}>;
}>;
export function createPackedRowStoreV1():PackedRowStoreV1;
export function sharedPackedRowStoreV1():PackedRowStoreV1;
/** 🗜️ A list of rows held as numbers of a store: four bytes per row, a row object only while someone reads it. */
export type PackedRowListV1=Readonly<{
 length:number;
 ids:Uint32Array;
 /** 🗜️ The live instance of the row at `index`, or undefined out of range. */
 at(index:number):unknown;
 /** 🗜️ A fresh row object made from the columns, kept by no weak reference. */
 freshAt(index:number):unknown;
 kindAt(index:number):string|undefined;
 pathAt(index:number):string|undefined;
 /** 🗜️ The rows from `from` to before `to`, as an array of live instances (the rows of one chunk). */
 slice(from?:number,to?:number):unknown[];
 /** 🗜️ All rows as one array that is kept weakly. */
 rows():unknown[];
 some(test:(kind:string,path:string)=>boolean):boolean;
 [Symbol.iterator]():IterableIterator<unknown>;
}>;
export function packRowListV1(store:PackedRowStoreV1,rows:readonly unknown[]):PackedRowListV1|undefined;
/** 🗜️ A builder of a packed row list that never holds a row object. */
export type PackedRowListBuilderV1=Readonly<{push(kind:string,path:string,fact:unknown):void;size():number;finish():PackedRowListV1}>;
export function createPackedRowListBuilderV1(store:PackedRowStoreV1):PackedRowListBuilderV1;
