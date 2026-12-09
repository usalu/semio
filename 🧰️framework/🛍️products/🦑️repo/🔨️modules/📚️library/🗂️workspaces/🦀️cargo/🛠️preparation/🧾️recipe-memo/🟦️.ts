import {createHash} from "node:crypto";
import {lstatSync,readFileSync,renameSync,writeFileSync,mkdirSync} from "node:fs";
import {dirname,join} from "node:path";
import {parseCargoPreparationStorageV1,type CargoPreparationStorageV1} from "../📦️storage/🟦️.ts";
import {admitCargoPreparationObservationV1,type CargoPreparationObservationV1} from "../🧾️custody/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const protocol=schema.definitions.Protocol.const;

/** 🧠️ The persisted memory of finished preparation recipes of one checkout: `read` answers the observation a recipe published last time, `write` keeps one; a missing, torn, oversized or inadmissible file answers nothing. */
export interface CargoRecipeMemoStoreV1{read(key:string):CargoPreparationObservationV1|undefined;write(key:string,observation:CargoPreparationObservationV1):void}

/** 🗝️ Names the file of one recipe of one checkout. */
export function cargoRecipeMemoPathV1(storage:CargoPreparationStorageV1,root:string,key:string):string{
 return join(storage.directory,createHash("sha256").update(JSON.stringify(["recipe",root,key])).digest("hex")+protocol.suffix);
}

/** 🧠️ Binds the recipe memory to the storage of one checkout; a write failure only costs the next run of the recipe.
 * @see ../🟦️.ts `preparedPair` */
export function cargoRecipeMemoStoreV1(storage:CargoPreparationStorageV1,root:string,scratch:string):CargoRecipeMemoStoreV1{
 parseCargoPreparationStorageV1(storage);
 const store:CargoRecipeMemoStoreV1={
  read:key=>{
   try{
    const path=cargoRecipeMemoPathV1(storage,root,key),info=lstatSync(path);
    if(!info.isFile()||info.size>protocol.maximumBytes)return undefined;
    const row=admitCargoPreparationObservationV1(JSON.parse(readFileSync(path,"utf8")));
    return row.root===root?row:undefined;
   }catch{return undefined;}
  },
  write:(key,observation)=>{
   try{
    const text=JSON.stringify(observation);if(Buffer.byteLength(text)>protocol.maximumBytes)return;
    mkdirSync(scratch,{recursive:true});const temporary=join(scratch,"recipe-"+createHash("sha256").update(key).digest("hex")+".tmp");
    writeFileSync(temporary,text);mkdirSync(dirname(cargoRecipeMemoPathV1(storage,root,key)),{recursive:true});renameSync(temporary,cargoRecipeMemoPathV1(storage,root,key));
   }catch{}
  },
 };
 return Object.freeze(store);
}
