import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import samples from "./🪣️minimum.json" with {type:"json"};
import {protectedArtifactInputChunkV1,protectedArtifactInputWorkAllowanceV1} from "../🟦️.ts";
import * as publication from "../../🟦️.ts";

test("unknown host memory uses the bounded minimum chunk",()=>{
 const db=new Database(":memory:"),q=db.query("SELECT 262144 AS encoded, 196608 AS decoded, CAST((?1*4.0/3+?2-1)/?2 AS INTEGER) AS budgetChunks");
 try{expect(typeof publication.stageNativePlatformProtectedArtifactInputsV1).toBe("function");for(const row of samples){const chunk=protectedArtifactInputChunkV1(row.total,row.available),oracle=q.get(row.total,row.allowanceChunk) as {encoded:number;decoded:number;budgetChunks:number};expect(chunk).toEqual({encoded:row.encoded,decoded:row.decoded});expect(chunk.encoded).toBe(oracle.encoded);expect(chunk.decoded).toBe(oracle.decoded);expect(oracle.budgetChunks).toBeGreaterThanOrEqual(Math.ceil(Math.ceil(row.total/3)*4/chunk.encoded));expect(protectedArtifactInputWorkAllowanceV1({roots:["r"],files:[{path:"a",bytes:row.total}]},row.allowanceChunk)).toBeGreaterThan(oracle.budgetChunks);}}finally{db.close();}
});
