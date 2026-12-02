import { readFile } from "node:fs/promises";
import { registerHooks } from "node:module";
import { resolve, join } from "node:path";
import { pathToFileURL } from "node:url";
import { KernelOriginalBootstrapStock, originalBootstrapStockFromWire } from "@semio-tech/framework-actor/retained-turn/bootstrap";
import { decodeFaultFromWire } from "@semio-tech/framework/app-channel";
import { decodePackValue } from "@semio-tech/framework/packs";
import { DEFAULT_SHARD_BUDGET } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🧵️shard-runtime/🟦️.ts";
import { driveInboundRequest } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/📥️inbound-request/🟦️.ts";

/** 📐️ Compares the rejected wire with the corrected form on the same installed BRep actor. */
const [modulePath, stockPath, tracePath] = process.argv.slice(2);
if (!modulePath || !stockPath || !tracePath) throw Error("Provide a BRep module, renderer work stock and browser trace");
const trace = await readFile(tracePath, "utf8");
const original = trace.split("\n").filter(line => line.includes(" [DEBUG] EXT_INVOKE ")).map(line =>
  JSON.parse(line.slice(line.indexOf(" [DEBUG] EXT_INVOKE ") + " [DEBUG] EXT_INVOKE ".length)),
).find(request => request.extensionId === "flow-extension-brep" && request.capability === "tessellate");
if (!original || typeof original.body !== "string") throw Error("No captured BRep tessellation envelope");

const stock = new KernelOriginalBootstrapStock(originalBootstrapStockFromWire(JSON.parse(await readFile(stockPath, "utf8"))));
const admission = stock.admit();
const preview2 = resolve(".cache/b/p/m/browser/prototype/modules/🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim");
const preview2Import = "../../🔌️plugin-modules/🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/";
registerHooks({
  resolve(specifier, context, next) {
    if (!specifier.startsWith(preview2Import)) return next(specifier, context);
    const name = specifier.slice(preview2Import.length);
    if (!/^[\w-]+\.js$/u.test(name)) throw Error("Invalid preview2 module name");
    return next(pathToFileURL(join(preview2, name)).href, context);
  },
});
const bridge = await import(pathToFileURL(join(resolve(modulePath), "🌉️bridge.js")).href);
const api = await bridge.createActorApi("flow-extension-brep#1", 1n, admission, () => BigInt(Math.floor(performance.now() * 1000)), {
  receipt: (value: Parameters<typeof stock.receive>[1]) => stock.receive(admission, value),
  hold: (fault: unknown) => stock.hold(admission, fault),
  succeed: () => stock.succeed(admission),
}, async (url: string) => WebAssembly.compile(await readFile(new URL(url))));
const deadline = AbortSignal.timeout(180_000);
let sequence = 0n;
async function invoke(capability: string, wire: string) {
  const reply = await driveInboundRequest({
    req: ++sequence,
    capability,
    payload: new TextEncoder().encode(wire),
    originInstanceId: 1,
    signal: deadline,
    submit: async events => {
      const turn = await api.poll(events, undefined, undefined, DEFAULT_SHARD_BUDGET);
      return { ...turn, original: turn };
    },
  });
  if (reply.status !== "answered") throw Error(capability + " " + reply.status + " after " + reply.turns + " turns");
  const { result } = reply;
  return "ok" in result
    ? { ok: true, payload: decodePackValue(result.ok), turns: reply.turns }
    : { ok: false, payload: decodeFaultFromWire(Array.from(result.fault), decodePackValue), turns: reply.turns };
}

const rejected = await invoke("tessellate", original.body);
const format = (value: unknown) => JSON.stringify(value, (_, field) => typeof field === "bigint" ? field.toString() : field);
if (rejected.ok || !format(rejected.payload).includes("tessellation request contains an undeclared member")) {
  throw Error("Failed to reproduce the mounted wire refusal " + format(rejected));
}
console.log("Captured seven-member request reproduced its undeclared-member refusal", rejected.turns);

const locations = { windowId: "procedural-preview", windowKindId: "procedural-preview" };
const number = (value: number) => ({ $schema: "number", value });
async function evaluate(operatorId: string, nodeHash: number, inputs: unknown) {
  for (let round = 0; round < 32; round += 1) {
    const answer = await invoke("evaluate", JSON.stringify({
      neuronId: operatorId, operatorId, nodeHash, operatorVersion: "fixture",
      inputJson: round === 0 ? JSON.stringify(inputs) : "", dependencyJson: "", roundUnits: 4096,
      resume: round !== 0, ...locations, extensionId: "flow-extension-brep",
    }));
    if (!answer.ok) throw Error(operatorId + " " + format(answer.payload));
    const payload = answer.payload as { done: boolean; output?: Record<string, unknown> };
    if (payload.done) return payload.output;
  }
  throw Error(operatorId + " did not settle");
}

const profile = await evaluate("brep.curve.polygon", 771, { radius: number(0.5), sides: number(6) });
if (!profile?.wire) throw Error("Polygon did not publish its wire");
const extrusion = await evaluate("brep.solid.extrude", 772, {
  wire: profile.wire, vector: { $schema: "vector", x: 0, y: 0, z: 6 },
});
const handle = (extrusion?.solid as { handle?: string } | undefined)?.handle;
if (!handle) throw Error("Extrusion did not publish its solid");

const corrected = JSON.stringify({ handle, tolerance: 0.05, nodeHash: "exactUnsigned", ...locations }).replace('"exactUnsigned"', "18446744073709551615");
const delivered = await invoke("tessellate", corrected);
if (!delivered.ok) throw Error("Corrected wire failed " + format(delivered.payload));
const publication = delivered.payload as { done: boolean; mesh?: { positions: unknown[]; indices: unknown[] } };
const vertices = (publication.mesh?.positions.length ?? 0) / 3;
const triangles = (publication.mesh?.indices.length ?? 0) / 3;
if (!publication.done || !Number.isInteger(vertices) || vertices < 12 || !Number.isInteger(triangles) || triangles < 20) {
  throw Error("Tessellation did not publish the hexagonal prism " + format({ vertices, triangles, done: publication.done }));
}
console.log("Corrected five-member request delivered geometry", format({ vertices, triangles, turns: delivered.turns }));
