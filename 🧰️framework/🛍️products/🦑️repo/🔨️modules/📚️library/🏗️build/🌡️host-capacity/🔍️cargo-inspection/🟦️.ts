import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import requestSchema from "../../⌨️command/🦀️cargo/📥️request/🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Selected.properties,contract=requestSchema.definitions.Configuration.const;

/** 📥 The part of a `repo cargo` request that inspection admission reads: the Rust parser of the verb (`read_request`) answers the same fields for the same words, the shared corpus of its request crate holds the vectors both answer. */
export type CargoInspectionRequestV1=Readonly<{store:string;configuration:string;kind:string;cargo:readonly string[]}>;

const kindOf=(verb:string|undefined):string|undefined=>Object.entries(contract.subcommands as Record<string,readonly string[]>).find(([,verbs])=>verbs.includes(verb??""))?.[0];

/** 📖 Reads the words after `repo cargo` like the Rust request parser: the closed options before the delimiter, the literal Cargo tail after it, the configuration of the environment mode; `undefined` for anything the parser refuses. */
export function readCargoInspectionRequestV1(words:readonly string[],environment:Readonly<Record<string,string|undefined>>):CargoInspectionRequestV1|undefined{
 const delimiter=words.indexOf(contract.delimiter),cargo=delimiter<0?[]:words.slice(delimiter+1),head=delimiter<0?words:words.slice(0,delimiter);
 if(delimiter<0||cargo.length===0||cargo.length>contract.maximumArguments||words.some(word=>word===""||word.length>contract.maximumArgumentLength))return;
 const names=contract.options as Record<string,string>,seen=new Map<string,string>(),flags=[names.freshLane,names.hold];
 for(let index=0;index<head.length;index++){
  const word=head[index]!,split=word.indexOf("="),flag=split<0?word:word.slice(0,split),key=Object.keys(names).find(name=>names[name]===flag);
  if(key===undefined||seen.has(key))return;
  if(flags.includes(flag)){if(split>=0)return;seen.set(key,"");continue;}
  const value=split<0?head[++index]:word.slice(split+1);
  if(value===undefined||value===""||value.startsWith(key==="capture"?"--":"-"))return;
  seen.set(key,value);
 }
 const store=seen.get("store"),configuration=seen.get("configuration"),inherited=environment.SEMIO_BUILD_MODE;
 if(store===undefined||configuration===undefined||!contract.stores.includes(store)||!contract.configurations.includes(configuration))return;
 if(inherited!==undefined&&inherited!==""&&inherited!==configuration)return;
 const kind=kindOf(cargo[0]);
 if(kind===undefined||seen.has("freshLane")&&store==="isolated")return;
 const parallelism=seen.get("parallelism");
 if(parallelism!==undefined&&parallelism!==contract.parallelism&&!(/^[0-9]+$/u.test(parallelism)&&Number(parallelism)>=1&&Number(parallelism)<=1024))return;
 return Object.freeze({store,configuration,kind,cargo});
}
const portableManifest=(name:string):boolean=>name.length<=256&&name.split("/").at(-1)==="Cargo.toml"
 && !/[\\:\p{Cc}]/u.test(name)&&name.split("/").every(part=>part!==""&&part!=="."&&part!=="..");

/** 🔍 Selects only isolated Cargo metadata that cannot resolve dependencies or change a lock. */
export function isolatedCargoInspectionV1(request:CargoInspectionRequestV1):Readonly<{manifest:string}>|undefined{
 if(request.store!==policy.store.const||request.kind!=="resolve"||request.cargo[0]!==policy.verb.const)return;
 const seen=new Set<string>();
 let manifest="Cargo.toml";
 for(let index=1;index<request.cargo.length;index++){
  const argument=request.cargo[index]!,boundary=argument.indexOf("="),key=boundary<0?argument:argument.slice(0,boundary);
  if(seen.has(key))return;
  seen.add(key);
  if(key==="--manifest-path"||key==="--format-version"){
   const value=boundary<0?request.cargo[++index]:argument.slice(boundary+1);
   if(value===undefined)return;
   if(key==="--format-version"){if(value!==policy.format.const)return;}
   else{if(!portableManifest(value))return;manifest=value;}
  }else if(boundary>=0||!["--offline","--locked","--frozen","--no-deps"].includes(key))return;
 }
 if(!seen.has("--no-deps")||!seen.has("--format-version"))return;
 const frozen=seen.has("--frozen"),offline=seen.has("--offline"),locked=seen.has("--locked");
 if(frozen?offline||locked:!offline||!locked)return;
 return Object.freeze({manifest});
}

/** 🪪 Reuses the registered request parser before choosing an inspection booking. */
export function isolatedCargoInspectionArgumentsV1(args:readonly string[],environment:Readonly<Record<string,string|undefined>>):boolean{
 if(args[0]!=="cargo")return false;
 const request=readCargoInspectionRequestV1(args.slice(1),environment);
 return request!==undefined&&isolatedCargoInspectionV1(request)!==undefined;
}
