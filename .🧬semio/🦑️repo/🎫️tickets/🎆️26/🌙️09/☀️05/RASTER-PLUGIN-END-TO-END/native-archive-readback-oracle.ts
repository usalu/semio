import { Database } from "bun:sqlite";
import cases from "./native-archive-readback-cases.json";
using db = new Database(":memory:");
const q = db.query("select case when ? then \"cancelled\" when ? then \"verified\" else \"refused\" end as result");
for (const row of cases) if ((q.get(row.cancelled, row.matches) as {result:string}).result !== row.result) throw Error("archive readback oracle mismatch");
console.log(`verified ${cases.length} archive readback cases`);
