import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020.js";
import fixture from "./natural-json-paid-contract.fixture.json" with { type: "json" };
import schema from "./natural-json-paid-contract.schema.json" with { type: "json" };

type Row = {kind:string; [key:string]:unknown};
type Case = {id:string;format:string;source:string;records:Row[];expect:string};
class Contract {
  phase = "admit"; index = 0; completed = 0; owners:string[] = []; rows:Row[] = []; result = ""; published = false;
  constructor(readonly data:Case) {}
  turn(funded:boolean) {
    if (!funded || this.phase === "done") return;
    switch (this.phase) {
      case "admit":
        if (this.data.format === "other") { this.result = "fallback"; this.phase = "done"; }
        else { this.owners.push("source", "parser", "projection"); this.phase = "project"; }
        break;
      case "project":
        if (this.index === this.data.records.length) { this.phase = "validate"; break; }
        this.rows.push(this.data.records[this.index++]!); break;
      case "validate": {
        const zones = new Set(this.rows.filter(r => r.kind === "zone").map(r => r.id));
        this.result = this.rows.some(r => r.kind === "ventilation" && !zones.has(r.zone)) ? "refuse" : this.rows.some(r => r.kind === "opaque") ? "notice" : "commit";
        this.phase = this.result === "refuse" ? "close" : "publish"; break;
      }
      case "publish": this.published = true; this.phase = "close"; break;
      case "close": if (this.owners.length) this.owners.pop(); else this.phase = "done"; break;
      default: throw Error("phase");
    }
    this.completed++;
  }
  cancel() { if (this.phase !== "done" && !this.published) { this.result = "cancelled"; this.phase = "close"; } }
}
const snap = (c:Contract) => JSON.stringify({phase:c.phase,index:c.index,completed:c.completed,owners:c.owners,rows:c.rows,result:c.result,published:c.published});
test("schema, independent JSON interpretation and paid custody laws", () => {
  const valid = new Ajv2020({strict:false}).compile(schema); expect(valid(fixture)).toBe(true);
  const db = new Database(":memory:");
  for (const data of fixture.cases as Case[]) {
    if (data.format === "native") {
      const model = JSON.parse(data.source);
      expect(data.records).toEqual([...model.zones.map((r:any)=>({kind:"zone",...r})), ...model.ventilation.map((r:any)=>({kind:"ventilation",...r}))]);
      const sql = db.query("select json_extract(?1, '$.ventilation[0].flow') as flow, json_extract(?1, '$.ventilation[0].zone') as zone").get(data.source) as {flow:number;zone:number};
      expect(sql.flow).toBe(0.4731); expect(sql.zone).toBe(model.ventilation[0].zone);
    } else if (data.format === "epjson") expect(Object.keys(JSON.parse(data.source))).toContain("Other:Unrepresentable");
    let normal = new Contract(data), history:number[]=[];
    while(normal.phase !== "done") { const before=snap(normal); normal.turn(false); expect(snap(normal)).toBe(before); normal.turn(true); history.push(normal.completed); }
    expect(normal.result).toBe(data.expect); expect(normal.owners).toEqual([]);
    if (data.expect === "notice") { expect(normal.published).toBe(true); expect(normal.rows.filter(r => r.kind === "opaque").map(r => r.name)).toEqual(["Other:Unrepresentable"]); }
    expect(history.every((x,i)=>i===0||x>history[i-1]!)).toBe(true);
    if(data.expect === "fallback") expect(normal.data.source).toBe(data.source);
    for(let stop=0;stop<history.length;stop++) {
      const c=new Contract(data); for(let i=0;i<stop;i++) c.turn(true);
      if(c.published || c.phase==="done") continue;
      c.cancel(); while(c.phase!=="done") c.turn(true);
      expect(c.published).toBe(false); expect(c.owners).toEqual([]);
      if(data.format!=="other") expect(c.result).toBe("cancelled");
    }
  }
  db.close();
});
