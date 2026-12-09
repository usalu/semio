import{brotliCompressSync,brotliDecompressSync,constants as zlibConstants}from"node:zlib";
import{canonicalJsonV1,decodeFactIndexV1,encodeFactIndexV1,openFactIndexV1}from"../🧮️fact-codec/🟨️.mjs";
import{graphStringInternerV1}from"../../../🧠️memory/🟨️.mjs";
import{P,fail,isObject,requireKeys,requireHex,requireCount,requireText}from"../🧱️guards/🟨️.mjs";
import{readVerifiedStampV1}from"../🔭️coverage/🟨️.mjs";
import{readEdgeReadsV1,readEnvironmentPartsV1}from"../🧵️edge-reads/🟨️.mjs";

/** 📌️ Admits the closed pointer to the newest generation: a manifest digest, or null after an explicit invalidation. */
export function readGenerationPointerV1(bytes){
 const value=JSON.parse(Buffer.from(bytes).toString("utf8"));
 requireKeys(value,["version","generation","manifest","parent"],["reason","verified"],"generation pointer");
 if(value.version!==1)throw fail("Generation pointer version 1 required");
 requireCount(value.generation,"generation");
 if(value.manifest!==null)requireHex(value.manifest,"manifest");
 if(value.parent!==null)requireHex(value.parent,"parent");
 if(value.reason!==undefined)requireText(value.reason,"reason",P.reasonMaximumCharacters);
 if(value.verified!==undefined)readVerifiedStampV1(value.verified);
 return Object.freeze(value);
}

/** 🚧️ Retains the exact finite notices of one sealed catalogue. */
export function readCatalogueUnavailableV1(value){
 if(!Array.isArray(value)||value.length>P.maximumOwners)throw fail("Bounded catalogue notices required");
 for(const row of value){
  requireKeys(row,["root","source","sha256","reason"],["project","missing"],"catalogue notice");
  requireText(row.root,"catalogue root");requireText(row.source,"catalogue source");requireHex(row.sha256,"catalogue source digest");
  if(row.project!==undefined)requireText(row.project,"catalogue project");
  if(typeof row.reason!=="string"||row.reason.length>P.textMaximumCharacters)throw fail("Bounded catalogue reason required");
  if(row.missing!==undefined&&(!Array.isArray(row.missing)||row.missing.length>P.maximumOwners||row.missing.some(name=>typeof name!=="string"||name.length>P.textMaximumCharacters)))throw fail("Bounded catalogue missing projects required");
 }
 return value;
}

/** 📜️ Admits one closed immutable generation manifest. */
export function readGenerationManifestV1(bytes){
 const value=JSON.parse(Buffer.from(bytes).toString("utf8"));
 requireKeys(value,["version","generation","parent","identity","implementation","env","membership","frontier","factIndex","global","owners","built"],["envParts","catalogueUnavailable","assembly"],"generation manifest");
 if(value.envParts!==undefined)readEnvironmentPartsV1(value.envParts);
 if(value.catalogueUnavailable!==undefined)readCatalogueUnavailableV1(value.catalogueUnavailable);
 if(value.assembly!==undefined){
  requireKeys(value.assembly,["sha256","bytes","registry","registrySource"],["inventories","projectFrames","end"],"generation assembly receipt");
  requireHex(value.assembly.sha256,"generation assembly digest");
  requireHex(value.assembly.registry,"generation assembly registry");
  requireHex(value.assembly.registrySource,"generation assembly registry source");
  requireCount(value.assembly.bytes,"generation assembly bytes",P.maximumAssemblyBytes);
  if(value.assembly.projectFrames!==undefined){
   const frames=value.assembly.projectFrames,owners=value.owners;
   if(!isObject(frames)||!isObject(owners)||Object.keys(frames).length!==Object.keys(owners).length)throw fail("Complete project frame index required");
   for(const [name,row] of Object.entries(frames)){
    if(!Object.hasOwn(owners,name))throw fail("Unknown project frame owner");
    requireKeys(row,owners[name]?.kind==="project"?["neighbors","offset","length","sha256"]:["neighbors"],[],"project frame");
    if(!Array.isArray(row.neighbors)||row.neighbors.length>P.maximumOwners||row.neighbors.some(next=>typeof next!=="string"||next!=="*"&&!Object.hasOwn(owners,next)))throw fail("Declared project frame neighbors required");
    if(row.offset!==undefined){
     requireCount(row.offset,"project frame offset",value.assembly.bytes);
     requireCount(row.length,"project frame length",value.assembly.bytes-row.offset);
     if(!row.length)throw fail("Nonempty project frame required");
     requireHex(row.sha256,"project frame digest");
    }
   }
  }
  if(value.assembly.end!==undefined){
   const end=value.assembly.end;
   requireKeys(end,["offset","length","sha256"],[],"generation assembly end row");
   requireCount(end.offset,"generation assembly end offset",value.assembly.bytes);
   requireCount(end.length,"generation assembly end length",value.assembly.bytes-end.offset);
   if(!end.length||end.offset+end.length!==value.assembly.bytes)throw fail("Final nonempty assembly end row required");
   requireHex(end.sha256,"generation assembly end digest");
  }
  if(value.assembly.bytes===0)throw fail("Generation assembly is empty");
  const {inventories}=value.assembly;
  if(inventories!==undefined){
   if(!Array.isArray(inventories)||inventories.length>P.maximumAssemblyInventories)throw fail("Bounded assembly inventories required");
   let previous="";
   for(const row of inventories){
    requireKeys(row,["namespace","digest"],[],"assembly inventory");
    if(row.namespace!=="build-input-closures"&&row.namespace!=="build-lock-closures")throw fail("Closed assembly inventory namespace required");
    requireHex(row.digest,"assembly inventory digest");
    const identity=row.namespace+":"+row.digest;
    if(identity<=previous)throw fail("Unique ordered assembly inventories required");
    previous=identity;
   }
  }
 }
 if(value.version!==1)throw fail("Generation manifest version 1 required");
 requireCount(value.generation,"generation");
 if(value.parent!==null)requireHex(value.parent,"parent");
 for(const key of["identity","implementation","env","membership","factIndex","global"])requireHex(value[key],key);
 if(value.frontier!==null)requireHex(value.frontier,"frontier");
 if(!isObject(value.owners)||Object.keys(value.owners).length>P.maximumOwners)throw fail("Bounded owner table required");
 for(const[name,row]of Object.entries(value.owners)){
  requireText(name,"owner name");requireKeys(row,["root","kind","fragment","bytes","edgesReads","targets"],["config","nativeRoot","tag","reads"],"generation owner");requireHex(row.edgesReads,"edgesReads");if(row.reads!==undefined)readEdgeReadsV1(row.reads);
  requireText(row.root,"owner root");if(!["project","unavailable"].includes(row.kind))throw fail("Closed owner kind required");
  requireHex(row.fragment,"fragment");requireCount(row.bytes,"fragment bytes",P.maximumFragmentBytes);
  if(!Array.isArray(row.targets)||row.targets.some(target=>typeof target!=="string"))throw fail("Target name list required");
  if(row.config!==undefined)requireText(row.config,"owner config");if(row.nativeRoot!==undefined)requireText(row.nativeRoot,"owner native root");if(row.tag!==undefined)requireText(row.tag,"owner tag",64);
 }
 requireKeys(value.built,["kind","base","dirty"],[],"generation provenance");
 if(!["cold","delta","refresh"].includes(value.built.kind))throw fail("Closed provenance kind required");
 if(value.built.base!==null)requireCount(value.built.base,"base generation");
 if(!Array.isArray(value.built.dirty)||value.built.dirty.some(name=>typeof name!=="string"))throw fail("Dirty owner list required");
 return Object.freeze(value);
}

/** 🧩️ Admits one closed owner fragment: the neutral node, its outgoing edges and the environment those edges were computed under. */
export function readGenerationFragmentV1(value){
 requireKeys(value,["version","name","root","kind","node","edges","targets"],["config","nativeRoot"],"generation fragment");
 if(value.version!==1)throw fail("Generation fragment version 1 required");
 requireText(value.name,"fragment name");requireText(value.root,"fragment root");
 if(!["project","unavailable"].includes(value.kind)||!Array.isArray(value.edges))throw fail("Closed fragment required");
 return value;
}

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

