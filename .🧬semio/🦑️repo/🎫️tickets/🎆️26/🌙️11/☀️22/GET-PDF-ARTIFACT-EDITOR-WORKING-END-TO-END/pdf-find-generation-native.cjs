const fs = require("node:fs");
const path = require("node:path");
const cp = require("node:child_process");

const source = path.join(__dirname, "pdf-find-generation-candidate.rs");
const binary = path.join(__dirname, "🗑️generated", "pdf-find-generation-test" + (process.platform === "win32" ? ".exe" : ""));
fs.mkdirSync(path.dirname(binary), { recursive: true });
if (fs.existsSync(binary)) throw new Error("candidate binary already exists");
try {
  const built = cp.spawnSync("rustup", ["run", "nightly-2026-07-20", "rustc", "--edition=2021", "--test", source, "-o", binary], { stdio: "inherit" });
  if (built.status !== 0) throw new Error("candidate compile failed");
  const tested = cp.spawnSync(binary, ["--nocapture"], { encoding: "utf8" });
  process.stdout.write(tested.stdout);
  process.stderr.write(tested.stderr);
  if (tested.status !== 0) throw new Error("candidate tests failed");
  const rows = [...tested.stdout.matchAll(/WIRE (\{[^\n]+\})/g)].map(match => JSON.parse(match[1]).generation);
  if (JSON.stringify(rows.sort()) !== JSON.stringify(["1", "18446744073709551615", "42"].sort())) throw new Error("independent JSON parser did not receive expected payloads");
  console.log("Independent JSON parser accepted all three Rust payloads.");
} finally {
  if (fs.existsSync(binary)) fs.unlinkSync(binary);
}
