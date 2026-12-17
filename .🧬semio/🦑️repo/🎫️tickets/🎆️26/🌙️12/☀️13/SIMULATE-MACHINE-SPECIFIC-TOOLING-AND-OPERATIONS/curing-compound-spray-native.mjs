import assert from "node:assert/strict";
import {mkdir, readFile, rm, writeFile} from "node:fs/promises";
import {join} from "node:path";

const root = import.meta.dir;
const fixture = JSON.parse(await readFile(join(root,"curing-compound-spray.json"),"utf8"));
const decimal = value => String(value) + (Number.isInteger(value) ? ".0" : "");
const array = values => "[" + values.map(value => Array.isArray(value) ? array(value) : decimal(value)).join(", ") + "]";
const placed = (points, shift) => points.map(point => point.map((value, axis) => value + shift[axis]));
const snake = field => field.replace(/[A-Z]/g, letter => "_" + letter.toLowerCase());
const cases = fixture.cases.map(row => {
    const shift = row.shift ?? [0, 0, 0];
    const stock = placed(fixture.stock, shift);
    const [start] = placed([row.start ?? fixture.start], shift);
    const settings = {...fixture.setup, ...row.setup};
    const setup = Object.entries(settings).map(([field, value]) =>
        snake(field) + ": " + (Array.isArray(value) ? array(value) : decimal(value))
    ).join(", ");
    const occupied = (row.occupied ?? []).map(bounds => placed(bounds, shift));
    const coated = (row.covered ?? []).map(bounds => placed(bounds, shift));
    const call = "plan_spray(" + [array(stock), array(start), row.fresh !== false, row.observedReady !== false,
        "Sprayer {" + setup + "}", "&" + array(occupied), "&" + array(coated)].join(", ") + ")";
    if (row.expect !== "Ok") return "assert_eq!(" + call + ".unwrap_err(), Refusal::" + row.expect + ", " + JSON.stringify(row.id) + ");";
    return "{let plan = " + call + ".expect(" + JSON.stringify(row.id) + ");" +
        "let [[x0,y0],[x1,y1]]=plan.footprint;" +
        "assert!(((x1-x0)*(y1-y0)-" + decimal(fixture.expected.area) + ").abs()<1e-9);" +
        "assert!((plan.duration-" + decimal(fixture.expected.duration) + ").abs()<1e-10);" +
        "assert!((plan.wet_volume-" + decimal(fixture.expected.wetVolume) + ").abs()<1e-12);" +
        "assert!((plan.liquid_draw-" + decimal(fixture.expected.liquidDraw) + ").abs()<1e-12);" +
        "assert!((plan.applied_film-" + decimal(settings.film) + ").abs()<1e-12);}";
});
const generated = join(root,"🗑️generated");
const source = join(generated,"curing-spray-law.rs");
const binary = join(generated,"curing-spray-law" + (process.platform === "win32" ? ".exe" : ""));
await mkdir(generated,{recursive:true});
try {
    const planner = await readFile(join(root,"curing-compound-spray.rs"),"utf8");
    await writeFile(source,planner+"\n#[test] fn neutral_curing_spray(){\n"+cases.join("\n")+"\n}\n");
    const build = Bun.spawnSync([process.argv[2] ?? "rustc","--edition","2024","--test",source,"-o",binary],{stdout:"inherit",stderr:"inherit"});
    assert.equal(build.exitCode,0);
    const check = Bun.spawnSync([binary],{stdout:"inherit",stderr:"inherit"});
    assert.equal(check.exitCode,0);
} finally {
    await rm(source,{force:true});
    await rm(binary,{force:true});
}
console.log("Native curing spray passed " + fixture.cases.length + " neutral cases.");
