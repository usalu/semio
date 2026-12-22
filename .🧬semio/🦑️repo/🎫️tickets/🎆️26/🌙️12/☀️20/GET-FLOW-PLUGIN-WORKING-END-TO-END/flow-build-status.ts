import { dirname, join } from "node:path";

const generated = join(dirname(import.meta.path), "🗑️generated");
const entries = [
 ["browser activation", join(generated, "playground-flow-live-after-ingress-fix.log")],
 ["direct browser smoke", join(generated, "native-flow-after-ingress-fix-watcher.log")],
 ["single-job numeric regression", join(generated, "native-flow-laws-numeric.log")],
 ["activation", join(generated, "playground-scene-transport-retry.log")],
 ["mounted tests", join(generated, "native-flow-mounted-direct.log")],
 ["scoped browser build", join(generated, "native-flow-scoped-browser-build.log")],
 ["standalone Wasm", join(generated, "native-flow-standalone-wasm.log")],
 ["fleet mounted tests", join(generated, "native-flow-fleet-mounted-recovery.log")],
 ["fleet Wasm", join(generated, "native-flow-fleet-wasm-recovery.log")],
 ["numeric launcher", join(generated, "native-flow-numeric-retry.log")],
 ["numeric Cargo", join(generated, "native-flow-numeric-after-lock.log")],
 ...process.argv.slice(2).map(path => ["component Cargo", path]),
];
const failure = /^error(?:[:\[]|:)|^test .*FAILED|\bFAIL\b/;
const checkpoint = /^test result:|^test .* \.\.\. ok|\[dev\] serving|^\[(?:native-build|component-jobs)\]/;
for (const [label, path] of entries) {
 const file = Bun.file(path);
 if (!await file.exists()) continue;
 const lines = (await file.text()).trimEnd().split("\n");
 const errors = [...new Set(lines.filter(line => failure.test(line)))].slice(-6);
 const progress = lines.filter(line => checkpoint.test(line)).slice(-2);
 const latestWork = lines.filter(line => /^\s*Compiling|^\[units\] miss/.test(line)).at(-1);
 console.log(label, ...[...errors, ...progress, ...(latestWork ? [latestWork] : [])].map(line => "\n " + line.slice(0, 320)));
}
