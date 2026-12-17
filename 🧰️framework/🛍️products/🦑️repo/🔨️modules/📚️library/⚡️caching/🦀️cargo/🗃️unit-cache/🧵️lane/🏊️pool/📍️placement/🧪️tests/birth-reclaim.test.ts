import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{laneBirthRequirementV1}from"../🟦️.ts";
import rows from"./birth-reclaim.json" with{type:"json"};

test("lane reclamation targets the exact aligned minimum and both host constraints",()=>{
 using db=new Database(":memory:");const oracle=db.query("SELECT ((max(min(?1,4294967296),min(?1,?2))+?3-1)/?3)*?3 AS required");
 for(const row of rows){const result=laneBirthRequirementV1({wantedBytes:row.wanted,requiredBytes:row.minimum,hostFreeBytes:row.hostFree,hostKeepBytes:row.floor,reservePercent:row.percent,alignBytes:row.align});expect(result.requiredBytes,row.name).toBe(row.required);expect(result.targetHostFreeBytes,row.name).toBe(row.target);expect(oracle.get(row.wanted,row.minimum,row.align),row.name).toEqual({required:row.required});expect(result.reclaimBytesAboveFloor,row.name).toBe(row.target-row.floor);}
});
