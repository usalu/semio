import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";

const root = import.meta.dir;
const fixture = await Bun.file(join(root, "drum-planer-pass.json")).json();
const output = join(root, "🗑️generated");
const source = join(output, "drum-planer-test.rs");
const binary = join(output, "drum-planer-test" + (process.platform === "win32" ? ".exe" : ""));
const rustc = process.argv[2] ?? "rustc";
const number = value => Number.isInteger(value) ? `${value}.0` : String(value);
const array = values => `[${values.map(value => Array.isArray(value) ? array(value) : number(value)).join(", ")}]`;
const fields = params => Object.entries(params).map(([field, value]) =>
    field.replace(/[A-Z]/g, letter => "_" + letter.toLowerCase()) + ": " + (Array.isArray(value) ? array(value) : number(value))).join(", ");
const common = ["radius", "width", "depth", "travel", "remainingWeb", "maximumDepth", "axisX", "bedHalfWidth"];

const cases = fixture.cases.map(row => {
    const parent = row.from ? fixture.cases.find(entry => entry.id === row.from) : row;
    const input = { ...parent, ...row, tool: { ...parent.tool, ...row.tool } };
    const drum = {};
    const mounting = {};
    for (const [field, value] of Object.entries(input.tool)) {
        const part = common.includes(field) ? drum : mounting;
        part[field] = value;
    }
    const kind = input.kind === "thicknesser" ? "Thicknesser" : "Jointer";
    const accepted = !row.accepted ? "" : `
        let plan = result.unwrap();
        assert!((plan.finished_z - ${number(row.expected.faceZ)}).abs() < 1e-12);
        assert!((plan.removed_volume - ${number(row.expected.removed)}).abs() < 1e-12);
        let [lo, hi] = plan.remainder;
        let volume = (0..3).map(|i| hi[i] - lo[i]).product::<f64>();
        assert!((volume - ${number(row.expected.remaining)}).abs() < 1e-12);
        let parts = preview::drum_planer_preview_segments(&plan, ${kind === "Thicknesser"}).unwrap();
        assert!(parts.iter().any(|segment| segment.role == "cutter"));
        assert!(parts.iter().any(|segment| segment.role == "${kind === "Thicknesser" ? "infeed-roller" : "outfeed-table"}"));
        assert!(parts.iter().all(|segment| segment.from.into_iter().chain(segment.to).all(f64::is_finite)));
    `;
    return `{
        let result = plan_drum_surface(${array(input.stock)}, ${input.certifiedTimber},
            PlanerDrum { ${fields(drum)} },
            PlanerFixture::${kind} { ${fields(mounting)} },
            ${array(input.feed)}, &${array(input.occupied)}, 1e-9);
        assert_eq!(result.is_some(), ${row.accepted}, "${row.id}");
        ${accepted}
    }`;
});
const planner = await Bun.file(join(root, "drum-planer-planner.rs")).text();
const preview = await Bun.file(join(root, "drum-planer-preview.rs")).text();
await mkdir(output, { recursive: true });
await Bun.write(source, planner + "\nmod preview {\n" + preview + "\n}\n#[test]\nfn neutral_fixture() {\n" + cases.join("\n") + "\n}\n");
const build = Bun.spawnSync([rustc, "--edition", "2024", "--test", source, "-o", binary], {
    stdout: "inherit", stderr: "inherit",
});
assert.equal(build.exitCode, 0);
const run = Bun.spawnSync([binary], { stdout: "inherit", stderr: "inherit" });
assert.equal(run.exitCode, 0);

