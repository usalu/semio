import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";

const root = import.meta.dir;
const fixture = await Bun.file(join(root, "palletizer-layer.json")).json();
const output = join(root, "🗑️generated");
const source = join(output, "palletizer-layer-test.rs");
const binary = join(output, "palletizer-layer-test" + (process.platform === "win32" ? ".exe" : ""));
const rustc = process.argv[2] ?? "rustc";
const number = value => Number.isInteger(value) ? `${value}.0` : String(value);
const render = value => Array.isArray(value) ? "[" + value.map(render).join(", ") + "]" : number(value);
const fields = fields => Object.entries(fields).map(([field, value]) =>
    field.replace(/[A-Z]/g, c => "_" + c.toLowerCase()) + ": " + render(value)).join(", ");

const cases = fixture.cases.map(row => {
    const parent = row.from ? fixture.cases.find(entry => entry.id === row.from) : row;
    const input = {...parent, ...row, machine: {...parent.machine, ...row.machine}};
    const check = row.success
        ? `let plan = outcome.unwrap_or_else(|fault| panic!("${row.id}: {fault:?}"));
            close(plan.destination, ${render(input.expected)});
            assert_eq!(plan.legs.iter().filter(|leg| leg.carried).count(), 3);
            assert_eq!(plan.legs.iter().filter(|leg| leg.open).count(), 2);
            assert!(plan.legs.windows(2).all(|pair| pair[0].to == pair[1].from));
            let preview = preview::palletizer_gesture(&plan);
            assert_eq!(preview.iter().filter(|line| line.role == "loaded-layer-route").count(), 3);
            assert_eq!(preview.iter().filter(|line| line.role == "closed-layer-jaw").count(), 24);
            assert!(preview.iter().all(|line| line.from.into_iter().chain(line.to).all(f64::is_finite)));

            let original = ${render(input.source)};
            let volume = |[min, max]: Bounds| (0..3).map(|i| max[i] - min[i]).product::<f64>();
            assert!((volume(original) - volume(plan.destination)).abs() < 1e-12);`
        : `assert_eq!(outcome.unwrap_err(), PalletizerFault::${row.fault}, "${row.id}");`;
    return `{
        let outcome = plan_palletizing_layer(Palletizer { ${fields(input.machine)} },
            ${render(input.source)}, ${render(input.pickup)}, ${render(input.pallet)},
            ${render(input.destination)}, ${number(input.mass)}, ${render(input.occupied)});
        ${check}
    }`;
});
const planner = await Bun.file(join(root, "palletizer-layer-planner.rs")).text();
const preview = await Bun.file(join(root, "palletizer-layer-preview.rs")).text();
await mkdir(output, {recursive: true});
await Bun.write(source, planner + "\nmod preview {\n" + preview + "\n}\n" + `
fn close(left: Bounds, right: Bounds) {
    for (a, b) in left.into_iter().flatten().zip(right.into_iter().flatten()) {
        assert!((a - b).abs() < 1e-12, "{left:?} {right:?}");
    }
}
#[test]
fn neutral_fixture() {
` + cases.join("\n") + "\n}\n");
const build = Bun.spawnSync([rustc, "--edition", "2024", "--test", source, "-o", binary], {stdout: "inherit", stderr: "inherit"});
assert.equal(build.exitCode, 0);
const run = Bun.spawnSync([binary], {stdout: "inherit", stderr: "inherit"});
assert.equal(run.exitCode, 0);
console.log("Passed " + cases.length + " neutral palletizer cases in Rust.");
