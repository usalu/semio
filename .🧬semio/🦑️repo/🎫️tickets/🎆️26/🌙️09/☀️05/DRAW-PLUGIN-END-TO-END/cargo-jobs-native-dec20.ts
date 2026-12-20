/** 🧪 Runs the live Cargo limit function against its checked-in neutral vectors. */
import assert from "node:assert/strict";
import { mkdir, readFile, rm } from "node:fs/promises";
import { join } from "node:path";

const cargo = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo";
const source = await readFile(join(cargo, "🦀️.rs"), "utf8");
const start = source.indexOf("\nfn limit_jobs(");
const end = source.indexOf("\nfn run(", start);
assert.ok(start >= 0 && end > start);
const rows = JSON.parse(await readFile(join(cargo, "🧪️tests", "jobs.json"), "utf8")) as {
    name: string;
    args: string[];
    limit: number;
    expected?: string[];
    error?: boolean;
}[];
const strings = (values: string[]) => "vec![" + values.map(value => JSON.stringify(value) + ".to_owned()").join(",") + "]";
const tests = rows.map((row, index) => {
    const expected = row.error ? "assert!(result.is_err());" : "result.unwrap(); assert_eq!(args, " + strings(row.expected!) + ");";
    return "#[test] fn case_" + index + "() { let mut args = " + strings(row.args) + "; let result = limit_jobs(&mut args, " + row.limit + "); " + expected + " }";
});
const output = join(import.meta.dir, "🗑️generated", "cargo-jobs-dec20");
await mkdir(output, { recursive: true });
try {
    const binary = join(output, process.platform === "win32" ? "jobs.exe" : "jobs");
    const compiler = Bun.spawn(["repo", "tools", "exec", "--light", "rustc", "--", "--test", "-", "-o", binary], {
        stdin: Buffer.from(source.slice(start, end) + "\n" + tests.join("\n")),
        stdout: "inherit",
        stderr: "inherit",
    });
    if (await compiler.exited !== 0) throw Error("Registered rustc did not compile the test");
    const suite = Bun.spawn([binary], { stdout: "inherit", stderr: "inherit" });
    if (await suite.exited !== 0) throw Error("Cargo jobs fixture failed");
} finally {
    await rm(output, { recursive: true, force: true });
}
