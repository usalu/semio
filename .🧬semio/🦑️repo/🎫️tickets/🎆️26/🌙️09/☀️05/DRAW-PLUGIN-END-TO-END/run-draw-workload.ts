/** 🧪️ Runs the authored Draw workflow and verifies its served publication under the calling browser capacity grant. */
import { join } from "node:path";

const [origin, pin, run, locale, scenario = "vector-workloads", shapeCount] = Bun.argv.slice(2);
if (!origin || !/^[a-f0-9]{64}$/u.test(pin ?? "") || !/^[a-z0-9]+(?:-[a-z0-9]+)*$/u.test(run ?? "") || !["en", "de"].includes(locale ?? "")) throw Error("Expected playground origin, component SHA-256, run name and explicit locale");
const base = new URL(origin);
if (!["127.0.0.1", "localhost", "[::1]"].includes(base.hostname) || base.protocol !== "http:") throw Error("Expected a loopback playground");
if (!["vector-workloads", "productive-edits"].includes(scenario)) throw Error("Unknown Draw workload");
if (shapeCount && (scenario !== "productive-edits" || !/^(48|192|768)$/u.test(shapeCount))) throw Error("Invalid Draw edit size");
const receipt = new URL(["🔌️plugin-modules", "🖍️draw", "🧾️receipt.json"].map(encodeURIComponent).join("/"), base);
const verifyPublication = async () => {
  const response = await fetch(receipt, { signal: AbortSignal.timeout(5000), cache: "no-store" });
  if (!response.ok) throw Error(`Draw receipt returned HTTP ${response.status}`);
  const identity = await response.json() as { wasmSha256?: string };
  if (identity.wasmSha256 !== pin) throw Error("Playground served a different Draw component");
};
await verifyPublication();
console.log("Verified Draw component", pin);

const generated = join(import.meta.dir, "🗑️generated", "performance-dec10");
const args = [
  "repo", "tools", "exec", "--light", "bun", "--",
  join(import.meta.dir, "draw-native-dev.ts"), generated, `browser-${run}-${locale}`,
  "✏️s/🔌️plugins/🖍️draw/📦️packages/🟦️typescript/📜️script.ts",
  "browser-acceptance", ...(scenario === "productive-edits" ? [scenario] : []),
  "--serve", origin, "--locale", locale, "--output", join(generated, `${run}-${locale}`),
  ...(scenario === "vector-workloads" ? ["--vector-workloads"] : []),
  ...(shapeCount ? ["--shape-count", shapeCount] : []),
];
const child = Bun.spawn(args, { stdout: "inherit", stderr: "inherit", stdin: "ignore" });
const interrupt = () => child.kill("SIGINT");
const terminate = () => child.kill("SIGTERM");
process.once("SIGINT", interrupt);
process.once("SIGTERM", terminate);
try {
  const status = await child.exited;
  if (status === 0) await verifyPublication();
  process.exitCode = status;
} finally {
  process.off("SIGINT", interrupt);
  process.off("SIGTERM", terminate);
}
