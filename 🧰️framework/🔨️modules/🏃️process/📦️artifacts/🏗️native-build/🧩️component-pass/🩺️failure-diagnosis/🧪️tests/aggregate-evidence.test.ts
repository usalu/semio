import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{nativeBuildFailureEvidenceV1}from"../🟦️.ts";
import cases from"./aggregate-evidence.json" with{type:"json"};

test("primary and cleanup evidence remain visible without changing the errors",()=>{
 using db=new Database(":memory:");const oracle=db.query("SELECT '[native-build] primary ' || ?1 || ': ' || ?2 || '; cleanup ' || ?3 || ': ' || ?4 AS line");
 for(const row of cases){const primary=Object.assign(new Error(row.primary.message),{name:row.primary.name}),cleanup=Object.assign(new Error(row.cleanup.message),{name:row.cleanup.name});expect(nativeBuildFailureEvidenceV1(primary,cleanup)).toBe(row.expected);expect(oracle.get(primary.name,primary.message,cleanup.name,cleanup.message)).toEqual({line:row.expected});}
 const large=Object.assign(new Error("start\n"+"x".repeat(2000)),{name:"NativeBuildReserveShortfallV1"}),line=nativeBuildFailureEvidenceV1(large,Error("cleanup\nfailed"));expect(line.length).toBeLessThan(1100);expect(line).toContain("primary NativeBuildReserveShortfallV1: start ");expect(line).toContain("cleanup Error: cleanup failed");expect(line).not.toContain("\n");
});
