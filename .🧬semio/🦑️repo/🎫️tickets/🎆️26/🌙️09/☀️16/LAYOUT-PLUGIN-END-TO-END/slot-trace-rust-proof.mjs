import { readFileSync, writeFileSync } from "node:fs";

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations";
const source = readFileSync(`${root}/🦀️.rs`, "utf8");
const start = source.indexOf("fn typed_operation_slot_transition(");
const end = source.indexOf("\n/// 🎰️ Reports", start);
if (start < 0 || end < 0) throw Error("slot transition source missing");
const fixture = readFileSync(`${root}/occupancy-trace-fixture.txt`, "utf8");
writeFileSync(process.argv[2], `${source.slice(start, end)}\n#[test] fn corpus() { let mut state = 0; for row in ${JSON.stringify(fixture)}.lines() { let v: Vec<u64> = row.split_whitespace().map(|x| x.parse().unwrap()).collect(); let (next, peak, transition) = typed_operation_slot_transition(state, v[0] as u32, v[1]); assert_eq!((peak, transition), (v[2], v[3] != 0)); state = next; } }\n`);
