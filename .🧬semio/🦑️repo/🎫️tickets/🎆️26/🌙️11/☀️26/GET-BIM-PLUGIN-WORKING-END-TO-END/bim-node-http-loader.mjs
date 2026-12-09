import { createHash } from "node:crypto";

const origin = new URL(process.env.BIM_NODE_PROBE_ORIGIN ?? "http://127.0.0.1:6304").origin;
export async function resolve(specifier, context, nextResolve) {
  const url = context.parentURL?.startsWith(origin + "/") ? new URL(specifier, context.parentURL).href : specifier;
  if (url.startsWith(origin + "/")) return { url, shortCircuit: true };
  return nextResolve(specifier, context);
}
export async function load(url, context, nextLoad) {
  if (!url.startsWith(origin + "/")) return nextLoad(url, context);
  const response = await fetch(url);
  if (!response.ok) throw Error(`Module ${url}: HTTP ${response.status}`);
  const source = new Uint8Array(await response.arrayBuffer());
  const bridge = new URL("/🔌️plugin-modules/🏬️bim/🌉️bridge.js", origin).href;
  if (url === bridge && createHash("sha256").update(source).digest("hex") !== process.env.BIM_NODE_BRIDGE_SHA256) throw Error("bridge changed before module evaluation");
  return { format: "module", source, shortCircuit: true };
}
