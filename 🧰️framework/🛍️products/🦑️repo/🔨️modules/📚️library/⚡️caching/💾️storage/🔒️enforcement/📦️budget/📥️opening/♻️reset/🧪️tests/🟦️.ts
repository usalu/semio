import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import budgetPolicy from "../../../🔣️policy.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {declareLibraryBuildTestEnvelopeV1} from "../../../../../../../🧪️testing/🪪️native-birth/🟦️.ts";
declareLibraryBuildTestEnvelopeV1({suite:"storage-opening"});

test("reset partitions equal the authored cache budget partitions and the obsolete-publication notice exists in every declared language",()=>{
 const db=new Database(":memory:");try{const authored=Object.entries(budgetPolicy.partitions as Record<string,{placement?:string}>).filter(([,row])=>row.placement!=="short-root").map(([id])=>id).sort(),declared=[...schema.$defs.Partition.enum].sort();expect(declared).toEqual(authored);const oracle=db.query("select group_concat(key) names from (select key from json_each(?1) order by key)").get(JSON.stringify(Object.fromEntries(authored.map(id=>[id,true]))))as{names:string};expect(oracle.names.split(",")).toEqual(declared);const texts=schema.$defs.InactivePublicationProtocol.const.texts as Record<string,{obsolete:string;attached:string}>;expect(Object.keys(texts).sort()).toEqual(["de","en"]);for(const language of Object.keys(texts)){expect(texts[language]!.obsolete).toContain("{partition}");expect(texts[language]!.obsolete).toContain("{directory}");expect(texts[language]!.attached).toContain("hdiutil detach");expect(texts[language]!.attached).toContain("{partition}");}}finally{db.close();}
});

test("image recovery requires current pressure and sufficient mounted slack",async()=>{
 const {imageRecoverySkipReasonV1,isImageRecoveryStillDueV1}=await import("../🧭️volume/🟦️.ts");
 const gib=1024**3,request={version:1 as const,device:4,requiredFreeBytes:24*gib},row={device:4,mountDevice:9,availableBytes:14*gib,totalBytes:100*gib,allocatedBytes:66*gib,usedBytes:50*gib};
 expect(imageRecoverySkipReasonV1(row,request)).toBeUndefined();expect(isImageRecoveryStillDueV1(row,request)).toBe(true);
 expect(imageRecoverySkipReasonV1({...row,device:5},request)).toBe("recovery-device-mismatch");
 expect(imageRecoverySkipReasonV1({...row,availableBytes:24*gib},request)).toBe("recovery-pressure-unconfirmed");
 expect(imageRecoverySkipReasonV1({...row,usedBytes:60*gib},request)).toBe("recovery-slack-insufficient");
 expect(isImageRecoveryStillDueV1({...row,mountDevice:4},request)).toBe(false);
});
