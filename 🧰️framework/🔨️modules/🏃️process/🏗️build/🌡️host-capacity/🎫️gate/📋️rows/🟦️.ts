import {lstatSync} from "node:fs";
import {join} from "node:path";
import ledger from "../🧬️schema/ledger.json" with {type:"json"};
import { refuseProcessV1 } from "../../../../📖️texts/🟦️.ts";

/** 🧭 Recognizes either reserved native marker, including an incomplete physical store. */
export function hasPhysicalCapacityStoreV1(directory:string):boolean{
 return [ledger.const.protocolFile,ledger.const.lockFile].some(file=>lstatSync(join(directory,file),{throwIfNoEntry:false})!==undefined);
}

/** 🔐 Keeps the directory-lock publisher outside a store owned by native transactions. */
export function requireDirectoryCapacityWriterV1(directory:string):void{
 if(hasPhysicalCapacityStoreV1(directory))throw refuseProcessV1("failed","build.native-capacity-ledger-requires-its-physical-writer");
}
