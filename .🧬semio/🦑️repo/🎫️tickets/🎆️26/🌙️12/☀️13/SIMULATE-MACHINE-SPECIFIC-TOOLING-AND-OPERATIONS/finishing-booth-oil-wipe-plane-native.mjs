import assert from "node:assert/strict";
import {join} from "node:path";

const root = import.meta.dir;
const fixture = await Bun.file(join(root, "finishing-booth-oil-wipe-plane.json")).json();
const bool = v => String(v);
const number = v => Number.isInteger(v) ? v + ".0" : String(v);
const array = v => "[" + v.map(x => Array.isArray(x) ? array(x) : number(x)).join(",") + "]";
const move = (bounds, d) => bounds.map(p => p.map((x, i) => x + d[i]));
const snake = k => k.replace(/[A-Z]/g, c => "_" + c.toLowerCase());
const build = (type, fields, convert) => type + "{" + Object.entries(fields).map(([k, v]) => snake(k) + ":" + convert(v)).join(",") + "}";
const generated = join(root, "🗑️generated");
const source = join(generated, "oil-wipe-plane-law.rs");
const binary = join(generated, "oil-wipe-plane-law" + (process.platform === "win32" ? ".exe" : ""));
const cases = fixture.cases.map(row => {
  const shift = row.shift ?? [0,0,0];
  const stock = move(row.stock ?? fixture.stock, shift);
  const [datum] = move([row.datum ?? fixture.datum], shift);
  const settings = build("Settings", {...fixture.settings, ...row.settings}, number);
  const hold = {...fixture.setup, ...row.setup};
  hold.support = move(hold.support, shift);
  const witness = build("Witness", hold, v => Array.isArray(v) ? array(v) : bool(v));
  const occupied = array((row.occupied ?? []).map(b => move(b,shift)));
  const checks = row.reference ? [
    "assert_eq!(plan.lanes.len()," + row.reference.lanes + ");",
    ...["area", "maximumOil", "travel", "volume"].map(k => "assert!((plan." + snake(k) + "-" + number(row.reference[k]) + ").abs()<1e-10);"),
    "assert!((plan.retraction[2]-plan.stock[1][2]-0.04).abs()<1e-10); assert_eq!(plan.wipe_lanes().next().unwrap()[0],plan.lanes.last().unwrap()[1]);",
    "assert!(plan.wipe_after<=1200.0 && plan.cure_after_wipe>=14400.0);",
  ].join("") : "";
  const result = row.expect === "Ok" ? "let plan=result.unwrap();" + checks :
    "assert_eq!(result.unwrap_err(),Refusal::" + row.expect + ");";
  return "#[test] fn " + row.id.replaceAll("-","_") + "(){let result=plan(" +
    [array(stock), bool((row.material ?? fixture.material) === "Timber"), array(datum), settings, witness, "&"+occupied].join(",") + ");" + result + "}";
});
await Bun.write(source, await Bun.file(join(root, "finishing-booth-oil-wipe-plane.rs")).text() + "\n" + cases.join("\n"));
const rust = Bun.which("rustc");
assert(rust);
const built = Bun.spawnSync([rust,"--edition","2024","--test",source,"-o",binary], {stderr:"pipe"});
assert.equal(built.exitCode,0,built.stderr.toString());
const tested = Bun.spawnSync([binary], {stderr:"pipe",stdout:"pipe"});
assert.equal(tested.exitCode,0,tested.stdout.toString()+tested.stderr.toString());
console.log(tested.stdout.toString());
