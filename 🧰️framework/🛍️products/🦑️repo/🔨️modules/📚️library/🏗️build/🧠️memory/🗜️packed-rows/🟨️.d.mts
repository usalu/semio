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
 kindOf(id:number):string|undefined;
 pathOf(id:number):string|undefined;
 size():number;
 stats():Readonly<{rows:number;strings:number;characters:number;bytes:number}>;
}>;
export function createPackedRowStoreV1():PackedRowStoreV1;
export function sharedPackedRowStoreV1():PackedRowStoreV1;
/** 🗜️ A list of rows held as numbers. */
export type PackedRowListV1=Readonly<{length:number;rows():unknown[];some(test:(kind:string,path:string)=>boolean):boolean}>;
export function packRowListV1(store:PackedRowStoreV1,rows:readonly unknown[]):PackedRowListV1|undefined;
