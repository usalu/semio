import {lstatSync} from "node:fs";
import {join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {readNativeImageRetirementFileV1} from "../../../📄️retirement-file/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const protocol=schema.definitions.ImageCustodyRecordProtocol.const;
type Captured=Readonly<{path:string;filename:string;stamp:string}>;

function readCustodyRecord(path:string):Readonly<{stamp:string}>{
 const file=readNativeImageRetirementFileV1(path,protocol.maximumBytes);
 let value:unknown;
 try{value=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(file.bytes));}catch{throw Error("Closed image custody record required");}
 if(validateJsonSchemaSubset(schema.definitions.ImageCustodyRecord,value,schema).length)throw Error("Closed image custody record required");
 return file;
}

/** 🏷️ Reads the optional declared custody record of an image directory; a present record must be the exact closed document, a foreign one refuses.
 * @see ../../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/📍️layout/🏷️custody.ts */
export function readNativeImageCustodyRecordV1(directory:string):Captured|undefined{
 const path=join(directory,protocol.filename);
 if(!lstatSync(path,{throwIfNoEntry:false}))return;
 return Object.freeze({path,filename:protocol.filename,stamp:readCustodyRecord(path).stamp});
}

/** 🔐️ Verifies the exact bytes and file identity of the declared custody record again before it is removed. */
export function requireNativeImageCustodyRecordUnchangedV1(record:Captured):void{
 if(readCustodyRecord(record.path).stamp!==record.stamp)throw Error("Original image custody record changed before cleanup");
}
