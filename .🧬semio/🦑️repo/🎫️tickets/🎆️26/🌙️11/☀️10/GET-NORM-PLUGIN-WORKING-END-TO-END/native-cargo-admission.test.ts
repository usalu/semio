/** 🧪️ Compares exact Cargo admission with an independent SQLite decision. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import rows from "./native-cargo-admission.json" with {type:"json"};
import hubRows from "./native-hub-admission.json" with {type:"json"};
import scopedRows from "./native-scoped-admission.json" with {type:"json"};
import {isExactCargoSyncV1,isExactHubCargoSyncV1,isScopedCargoTupleV1} from "./native-cargo-admission.ts";
test("only the exact Cargo sync takes the policy minimum",()=>{const db=new Database(":memory:"),q=db.query("SELECT ?1=?2 AND ?3=?4 AND ?5=2 AND ?6=?7 AND ?8=?9 AS eligible");for(const r of rows){const expected=Boolean((q.get(r.target,"workspace:deps-cargo",r.program,"native",r.args.length,r.args[0],"sync",r.args[1],"cargo") as {eligible:number}).eligible);expect(isExactCargoSyncV1(r.target,r.program,"native",r.args)).toBe(expected);expect(expected).toBe(r.minimum);}db.close();});

test("only the exact Hub sync takes the policy minimum",()=>{const db=new Database(":memory:"),q=db.query("SELECT ?1=?2 AND ?3=?4 AND ?5=1 AND ?6=?7 AS eligible");for(const r of hubRows){const expected=Boolean((q.get(r.target,"workspace:deps-cargo",r.program,"hub",r.args.length,r.args[0],"sync") as {eligible:number}).eligible);expect(isExactHubCargoSyncV1(r.target,r.program,"hub",r.args)).toBe(expected);expect(expected).toBe(r.minimum);}db.close();});

test("only the closed script and manifest pairs are admitted",()=>{const db=new Database(":memory:"),q=db.query("SELECT (?1=?2 AND ?3=?4) OR (?1=?5 AND ?3=?6) OR (?1=?7 AND ?3=?8) AS accepted");for(const r of scopedRows){const expected=Boolean((q.get(r.script,"sync-hub-cargo.ts",r.manifest,"🌎️hub/Cargo.toml","sync-framework-cargo.ts","🧰️framework/Cargo.toml","sync-din4108-cargo.ts","✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/Cargo.toml") as {accepted:number}).accepted);expect(isScopedCargoTupleV1(r.script,r.manifest)).toBe(expected);expect(expected).toBe(r.accepted);}db.close();});
