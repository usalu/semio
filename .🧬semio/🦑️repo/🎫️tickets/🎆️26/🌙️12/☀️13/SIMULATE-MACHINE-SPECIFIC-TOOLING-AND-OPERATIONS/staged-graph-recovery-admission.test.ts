import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
const {plannedEdits}=await import("./stage-native-graph-recovery-bridge.mjs");
const source=plannedEdits.find(([p])=>p.endsWith("📨️graph-recovery/🟦️.ts"))[2];
const js=new Bun.Transpiler({loader:"ts"}).transformSync(source);
const {graphRecoveryAdmissionV1}=await import("data:text/javascript;base64,"+Buffer.from(js).toString("base64"));
const cases=[
 {segments:["graph-recovery"],marker:"1",workspace:"/repo",caller:"/repo",accepted:true},
 {segments:["graph-recovery"],marker:"1",workspace:"/repo",caller:"/other",accepted:false},
 {segments:["graph-recovery"],marker:"0",workspace:"/repo",caller:"/repo",accepted:false},
 {segments:["graph-recovery"],marker:undefined,workspace:"/repo",caller:"/repo",accepted:false},
 {segments:["graph-recovery","extra"],marker:"1",workspace:"/repo",caller:"/repo",accepted:false},
 {segments:["graph"],marker:"1",workspace:"/repo",caller:"/repo",accepted:false},
];
test("graph recovery admission agrees with independent SQLite and rejects mismatched caller",()=>{
 const db=new Database(":memory:");
 try{for(const row of cases){const oracle=db.query("select ?1=1 and ?2='graph-recovery' and ?3='1' and ?4=?5 as accepted").get(row.segments.length,row.segments[0]??null,row.marker??null,row.workspace,row.caller) as {accepted:number|null};expect(Boolean(oracle.accepted)).toBe(row.accepted);expect(graphRecoveryAdmissionV1(row.segments,row.marker,row.workspace,row.caller)).toBe(row.accepted)}}finally{db.close()}
});
