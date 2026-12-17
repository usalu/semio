import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import rows from"./mounted-loss.json";
import{mountedLossAdmissionV1}from"../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📤️republish/🪦️loss/🟦️.ts";
test("missing mounted image settlement requires both absences and empty system rosters",()=>{const db=new Database(":memory:");for(const row of rows){const o=db.query("select (?1 and ?2 and ?3=0 and ?4=0) as ok").get(+row.canonicalSafe,+row.retainedAbsent,row.uuidCount,row.pathCount) as{ok:number};expect(Boolean(o.ok)).toBe(row.expected);expect(mountedLossAdmissionV1(row)).toBe(row.expected);}db.close();});
