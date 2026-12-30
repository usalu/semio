import { dirname, join } from "node:path";

/** 🔎️ Type-checks the browser sweeps of this ticket with the workspace TypeScript; only diagnostics of ticket files are printed and counted.
 * Usage: `repo <this file>` from the repo root. */
const ticket = import.meta.dir;
const files = ["journey-kit.ts", "pdf-pane-journey.ts", "sweep-experience.ts", "sweep-batch2.ts", "sweep-timings.ts", "sweep-persistence.ts", "sweep-removal.ts", "wave3-fixtures.ts", "sweep-fidelity.ts", "sweep-boot.ts", "sweep-conflict.ts", "compare-reload.ts", "sweep-photo-sizes.ts", "sweep-protect.ts", "sweep-pages.ts", "reload-profile.ts", "sweep-wide-edit.ts", "sweep-reload-large.ts", "sweep-many-edits.ts", "sweep-large-edits.ts", "sweep-recheck.ts", "sweep-clipboard.ts", "sweep-dense.ts", "probe-memory.ts", "sweep-wave3.ts", "sweep-content.ts"].map(name => join(ticket, name));
const run = Bun.spawnSync(["node", join(process.cwd(), "node_modules/typescript/bin/tsc"), "--noEmit", "--pretty", "false", "--strict", "--skipLibCheck", "--allowImportingTsExtensions", "--allowJs", "--resolveJsonModule", "--target", "es2023", "--lib", "es2023,dom,dom.iterable", "--module", "esnext", "--moduleResolution", "bundler", "--types", "bun,node", ...files], { stdout: "pipe", stderr: "pipe", cwd: process.cwd() });
const lines = `${run.stdout}${run.stderr}`.split("\n");
const own = lines.filter(line => files.some(file => line.includes(file.slice(dirname(ticket).length + 1))));
console.log(own.join("\n") || "no diagnostics in ticket files");
console.log(`tsc exit ${run.exitCode}, ${lines.filter(line => / error TS/u.test(line)).length} diagnostics in all, ${own.length} in ticket files`);
if (lines.length && !lines.some(line => / error TS/u.test(line)) && run.exitCode !== 0) console.log(lines.slice(0, 20).join("\n"));
