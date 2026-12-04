/** 🗜️ Encodes and validates the bounded packed documents of a graph generation. */
import{brotliCompressSync,brotliDecompressSync,constants as zlibConstants}from"node:zlib";
import{graphStringInternerV1}from"../../../🧠️memory/🟨️.mjs";
import{P,fail,requireKeys}from"../🧱️guards/🟨️.mjs";
import{canonicalJsonV1,decodeFactIndexV1,encodeFactIndexV1,openFactIndexV1}from"../🧮️fact-codec/🟨️.mjs";

/** 📦️ Refuses canonical UTF8 and compressed documents beyond the same finite reader byte ceiling before publication. */
export function packGenerationDocumentV1(value,maximumBytes){
 if(!Number.isSafeInteger(maximumBytes)||maximumBytes<1||maximumBytes>P.maximumIndexBytes)throw fail("Finite generation document byte limit required");
 const text=canonicalJsonV1(value),expandedBytes=Buffer.byteLength(text,"utf8");if(expandedBytes>maximumBytes)throw fail("Stored document exceeds its finite limit ("+expandedBytes+" bytes expanded, limit "+maximumBytes+")");
 const bytes=brotliCompressSync(Buffer.from(text,"utf8"),{params:{[zlibConstants.BROTLI_PARAM_QUALITY]:P.brotliQuality,[zlibConstants.BROTLI_PARAM_LGWIN]:P.brotliWindow,[zlibConstants.BROTLI_PARAM_SIZE_HINT]:expandedBytes}});
 if(bytes.length>maximumBytes)throw fail("Stored document exceeds its finite limit ("+bytes.length+" bytes packed, limit "+maximumBytes+")");return bytes;
}
/** 🗜️ Packs the logical fact index into its binary document (`🧮️fact-codec`) and brotli: refuses an expanded or packed size beyond the finite reader byte ceiling before publication and answers the expanded size. */
export function packFactIndexV1(index,maximumBytes){
 if(!Number.isSafeInteger(maximumBytes)||maximumBytes<1||maximumBytes>P.maximumIndexBytes)throw fail("Finite generation document byte limit required");
 return packFactIndexBytesV1(encodeFactIndexV1(index,{maximumBytes}),maximumBytes);
}
/** 🧊️ Brotli packs the binary document of a fact index (the bytes `encodeFactIndexV1` or the streaming patch wrote) and answers its expanded size. */
export function packFactIndexBytesV1(raw,maximumBytes){
 if(!Number.isSafeInteger(maximumBytes)||maximumBytes<1||maximumBytes>P.maximumIndexBytes)throw fail("Finite generation document byte limit required");
 const bytes=brotliCompressSync(raw,{params:{[zlibConstants.BROTLI_PARAM_QUALITY]:P.brotliQuality,[zlibConstants.BROTLI_PARAM_LGWIN]:P.brotliWindow,[zlibConstants.BROTLI_PARAM_SIZE_HINT]:raw.length}});
 if(bytes.length>maximumBytes)throw fail("Stored document exceeds its finite limit ("+bytes.length+" bytes packed, limit "+maximumBytes+")");return{bytes,expandedBytes:raw.length};
}
/** 📖️ Reads a packed fact index within the finite reader ceiling straight from the binary document, without any intermediate text. */
export function unpackFactIndexV1(bytes,maximumBytes){return readFactIndexV1(decodeFactIndexV1(brotliDecompressSync(bytes,{maxOutputLength:maximumBytes}),{maximumBytes,share:text=>graphStringInternerV1.share(text)}));}
/** 🪶️ Opens a packed fact index for verification only: strings, facts and rows stay in the document until they are read (`🧮️fact-codec` `openFactIndexV1`). */
export function openPackedFactIndexV1(bytes,maximumBytes,name){return openRawFactIndexV1(brotliDecompressSync(bytes,{maxOutputLength:maximumBytes}),maximumBytes,name);}
/** 🪟️ Opens the binary document of a fact index (not brotli packed) as a view. */
export function openRawFactIndexV1(raw,maximumBytes,name){return openFactIndexV1(raw,{maximumBytes,name,share:text=>graphStringInternerV1.share(text)});}

function readFactIndexV1(value){
 requireKeys(value,["version","owners","rows","classes"],[],"fact index");
 if(value.version!==1||!Array.isArray(value.owners)||!Array.isArray(value.rows)||!Array.isArray(value.classes))throw fail("Closed fact index required");
 const owners=value.owners.length,rows=value.rows.length;
 for(const cls of value.classes){
  requireKeys(cls,["r","o"],[],"fact class");
  if(!Array.isArray(cls.r)||!Array.isArray(cls.o)||cls.r.some(id=>!Number.isSafeInteger(id)||id<0||id>=rows)||cls.o.some(id=>!Number.isSafeInteger(id)||id<0||id>=owners))throw fail("Fact class references out of range");
 }
 return value;
}
