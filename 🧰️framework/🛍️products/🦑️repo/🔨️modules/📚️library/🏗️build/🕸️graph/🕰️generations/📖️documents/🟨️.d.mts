/** 📌️ Admits the closed pointer to the newest generation. */
export function readGenerationPointerV1(bytes:Uint8Array):Readonly<Record<string,unknown>>;
/** 📜️ Admits one closed immutable generation manifest. */
export function readGenerationManifestV1(bytes:Uint8Array):Readonly<Record<string,any>>;
/** 🧩️ Admits one closed owner fragment. */
export function readGenerationFragmentV1(value:unknown):any;

import type {FactIndexV1} from "../🟨️.mjs";
/** 📦️ Encodes one canonical document within the expanded and packed reader byte ceiling. */
export function packGenerationDocumentV1(value:unknown,maximumBytes:number):Uint8Array;
export function packFactIndexV1(index:FactIndexV1,maximumBytes:number):{bytes:Uint8Array;expandedBytes:number};
export function unpackFactIndexV1(bytes:Uint8Array,maximumBytes:number):FactIndexV1;
/** 🪶️ Opens a packed fact index for verification only: rows become objects when they are read. */
export function openPackedFactIndexV1(bytes:Uint8Array,maximumBytes:number,name?:string):import("../🧮️fact-codec/🟨️.mjs").FactCodecOpenIndexV1;
export function openRawFactIndexV1(raw:Uint8Array,maximumBytes:number,name?:string):import("../🧮️fact-codec/🟨️.mjs").FactCodecOpenIndexV1;
export function packFactIndexBytesV1(raw:Uint8Array,maximumBytes:number):{bytes:Uint8Array;expandedBytes:number};
/** 🚧️ Decodes the unavailable projects retained by a sealed catalogue. */
export function readCatalogueUnavailableV1(value:unknown):readonly import("../🔌️load/🟨️.mjs").WithheldProjectV1[];
