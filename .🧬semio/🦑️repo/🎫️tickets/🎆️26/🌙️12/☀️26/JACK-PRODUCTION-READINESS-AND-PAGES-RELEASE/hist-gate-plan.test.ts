import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {bindHistoricalDiagnosticV1} from "./hist-gate-diagnostic";
test("binds exact historical and union cases",async()=>{
 const bytes=await Bun.file(import.meta.dirname+"/🗑️generated/framework-historical-native-plan.json").bytes(),plan=bindHistoricalDiagnosticV1(bytes),db=new Database(":memory:");
 db.run("CREATE TABLE historical(c TEXT PRIMARY KEY)");db.run("CREATE TABLE target(c TEXT PRIMARY KEY)");
 for(const c of plan.historicalCases)db.run("INSERT INTO historical VALUES (?)",[c]);for(const c of plan.unionCases)db.run("INSERT INTO target VALUES (?)",[c]);
 expect((db.query("SELECT COUNT(*) AS n FROM historical WHERE c NOT IN (SELECT c FROM target)").get() as any).n).toBe(0);
 expect(plan.unionCases.length).toBe(5827);db.close();
 const changed=new Uint8Array(bytes);changed[0]^=1;expect(()=>bindHistoricalDiagnosticV1(changed)).toThrow();
});
