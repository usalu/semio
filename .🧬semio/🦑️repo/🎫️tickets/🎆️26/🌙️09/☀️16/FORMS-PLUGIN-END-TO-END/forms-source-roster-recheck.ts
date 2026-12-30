import { resolve, sep } from "node:path";

const root = process.cwd();
const baseline = ["20261226T223222546Z-78304-xubyhm", "20261227T005908768Z-809-xg2nqx"];
const logs = await Promise.all(baseline.map(id => Bun.file(resolve(root, ".cache/f/runs", id, "output.log")).text()));
const tests = [...new Set(logs.flatMap(log => log.split("\n").filter(line => /^(?:[^\s]+\/)+[^\s]+\.(?:ts|tsx):$/u.test(line)).map(line => line.slice(0, -1))))];
if (tests.length !== 52) throw new Error(`The established Forms roster should have 52 files, received ${tests.length}`);
for (const test of tests) {
  const full = resolve(root, test);
  if (!full.startsWith(root + sep) || test.split("/").includes("..") || !await Bun.file(full).exists()) throw new Error(`Roster entry is unavailable: ${test}`);
}
console.log(`Running the retained 52-file Forms source-test roster on the live workspace`);
const child = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", "test", "--reporter=dot", ...tests.map(test => "./" + test)], { cwd: root, stdin: "inherit", stdout: "inherit", stderr: "inherit" });
process.exitCode = await child.exited;
