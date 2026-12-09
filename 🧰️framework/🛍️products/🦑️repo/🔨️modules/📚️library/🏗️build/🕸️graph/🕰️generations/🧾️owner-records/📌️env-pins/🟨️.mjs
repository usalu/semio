import { refuseBuildV1 } from "../../../../📖️texts/🟦️.ts";
import{createHash}from"node:crypto";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import{environmentDigestV1,environmentPartsV1}from"../../🌍️environment/🟨️.mjs";
import{canonicalJsonV1,compareCodePointsV1 as cp}from"../../🧮️fact-codec/🟨️.mjs";
import{indexEnvironmentV1}from"../../🧩️environment-components/🟨️.mjs";
import{ownerTableOfManifestV1}from"../🪞️reader/🟨️.mjs";

/** 📼️ The declared limits of environment pins; the schema file is the single source. */
export const ENV_PIN_POLICY_V1=Object.freeze(structuredClone(schema.definitions.Policy.const));
const P=ENV_PIN_POLICY_V1,HEX=/^[0-9a-f]{64}$/u,FILE=new RegExp(`^(\\d{${P.seqDigits}})-([0-9a-f]{${P.envDigits}})\\.json$`,"u"),FIELDS=["version","kind","identity","env","base","parts","facts","head","seq","at","by"];
const sha=text=>createHash("sha256").update(text).digest("hex");

/** 🧷️ The digest of the observation rows of each owner of `names` in a decoded fact index (`owners`, `rows`, `classes` of the index): the SHA-256 of the sorted unique row digests the owner consumes, a row digest being the SHA-256 of the canonical JSON of `[kind, path, fact]`. Owners the index does not list are left out (not observed). `neutral` rewrites the path of every row before it is hashed (the checkout root of this machine replaced by the root token), so the digest of an owner is the same on every checkout: records made on one machine hold on another whose files are the same. */
export function ownerFactDigestsV1(index,names,neutral=text=>text){
 const wanted=new Set(names),lists=new Map(),hashes=new Map(),out={};
 index.owners.forEach((name,id)=>{if(wanted.has(name))lists.set(id,[]);});
 const hashOf=at=>{let hash=hashes.get(at);if(hash===undefined){const row=index.rows[at];hash=sha(canonicalJsonV1([row.kind,neutral(row.path),row.fact]));hashes.set(at,hash);}return hash;};
 for(const cls of index.classes)for(const owner of cls.o){const list=lists.get(owner);if(list)for(const at of cls.r)list.push(hashOf(at));}
 for(const[id,list]of lists)out[index.owners[id]]=sha(canonicalJsonV1([...new Set(list)].sort(cp)));
 return Object.freeze(out);
}

/** 📌️ The pin a stored document stands for: its environment index and the facts it observed, judged only when the parts digest to the environment. */
export function pinOfDocumentV1(document){
 const parts=environmentPartsV1(document.parts);
 if(environmentDigestV1(parts)!==document.env)return undefined;
 const facts=document.facts;
 return Object.freeze({environment:document.env,index:indexEnvironmentV1(parts),facts:name=>facts[name],base:document.base,identity:document.identity,seq:document.seq});
}

/** 🔍️ Admits one stored pin: closed, bounded, hex digests, the parts digesting to the environment. */
export function readEnvPinV1(bytes){
 if(bytes.length>P.maximumBytes)throw refuseBuildV1("invalid","graph.pin-within-its-byte-limit-required");
 const value=JSON.parse(Buffer.from(bytes).toString("utf8"));
 if(value===null||typeof value!=="object"||Array.isArray(value)||Object.keys(value).sort().join()!==[...FIELDS].sort().join())throw refuseBuildV1("invalid","graph.closed-environment-pin-required");
 const count=item=>Number.isSafeInteger(item)&&item>=0;
 if(value.version!==1||value.kind!=="pin"||!HEX.test(value.identity)||!HEX.test(value.env)||!Number.isSafeInteger(value.base)||value.base<-1||!count(value.seq)||!count(value.at)||typeof value.by!=="string"||value.by.length<1||value.by.length>200)throw refuseBuildV1("invalid","graph.environment-pin-fields-required");
 if(value.head!==null&&!(typeof value.head==="string"&&HEX.test(value.head)))throw refuseBuildV1("failed","graph.hex-digest-or-null-as-the-head");
 if(value.facts===null||typeof value.facts!=="object"||Array.isArray(value.facts)||!Object.values(value.facts).every(digest=>typeof digest==="string"&&HEX.test(digest)))throw refuseBuildV1("invalid","graph.hex-digest-per-owner-required-in-the");
 if(pinOfDocumentV1(value)===undefined)throw refuseBuildV1("invalid","graph.pin-parts-must-digest-to-the-environment");
 return Object.freeze(value);
}

/** 🗄️ The store of environment pins on a file port: `put` publishes the pin of a read (the manifest it returned, the sealed generation it started from, the facts it observed, `head`: the digest of the overlay manifest the read stored, the base of the next overlay read, or null; a read that stored none keeps the head of the pin before it when that was built on the same sealed generation) on top of the newest pin, carrying the facts of that pin for owners this read did not observe, and writes nothing when that changes neither environment nor facts nor base; `newest` answers the newest readable pin document (undefined for none), skipping damaged files, `pin` the pin it stands for. */
export function createEnvPinStoreV1({fs,root,now=Date.now}){
 const files=async()=>(await fs.names(root)).filter(file=>FILE.test(file)).sort((a,b)=>cp(b,a));
 async function newest({signal}={}){
  for(const file of(await files()).slice(0,P.candidates)){
   signal?.throwIfAborted();
   const bytes=await fs.read(`${root}/${file}`);
   if(bytes)try{const document=readEnvPinV1(bytes);if(Number(FILE.exec(file)[1])===document.seq)return document;}catch{}
  }
  return undefined;
 }
 async function put({manifest,identity,base,facts={},head,by,signal}){
  if(!manifest?.envParts||typeof manifest.env!=="string")return undefined;
  const parts=environmentPartsV1({...manifest.envParts,owners:ownerTableOfManifestV1(manifest)});
  if(environmentDigestV1(parts)!==manifest.env)return undefined;
  const previous=await newest({signal}),kept=head===undefined?(previous?.identity===identity&&previous.base===base?previous.head:null):head,merged={...previous?.identity===identity?previous.facts:{},...facts};
  const same=previous&&previous.env===manifest.env&&previous.identity===identity&&previous.base===base&&previous.head===kept&&canonicalJsonV1(previous.facts)===canonicalJsonV1(merged);
  if(same)return previous;
  const document={version:1,kind:"pin",identity,env:manifest.env,base,parts,facts:merged,head:kept,seq:(previous?.seq??-1)+1,at:now(),by};
  const bytes=Buffer.from(canonicalJsonV1(document));readEnvPinV1(bytes);
  await fs.write(`${root}/${String(document.seq).padStart(P.seqDigits,"0")}-${document.env.slice(0,P.envDigits)}.json`,bytes,{ifAbsent:true});
  return Object.freeze(document);
 }
 const pin=async options=>{const document=await newest(options);return document&&pinOfDocumentV1(document);};
 return Object.freeze({put,newest,pin});
}
