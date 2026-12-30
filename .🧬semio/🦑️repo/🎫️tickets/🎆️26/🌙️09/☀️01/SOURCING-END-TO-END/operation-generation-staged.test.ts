import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import fixture from "./operation-generation-transition.json";

const root = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects");
const patch = readFileSync(resolve(import.meta.dir, "operation-generation-transition.patch"), "utf8");
const overlay = new Map<string,string>();
for (const part of patch.split(/^--- a\//mu).slice(1)) {
  const file = resolve(part.split("\n")[0]!);
  let source = readFileSync(file, "utf8");
  for (const hunk of part.split(/^@@[^\n]*\n/mu).slice(1)) {
    const lines = hunk.split("\n"); while (lines.at(-1) === "") lines.pop();
    const before = lines.filter(line => line.startsWith(" ") || line.startsWith("-")).map(line => line.slice(1)).join("\n");
    const after = lines.filter(line => line.startsWith(" ") || line.startsWith("+")).map(line => line.slice(1)).join("\n");
    if (!before || source.indexOf(before) < 0 || source.indexOf(before) !== source.lastIndexOf(before)) throw Error("overlay anchor mismatch");
    source = source.replace(before, after);
  }
  overlay.set(file, source);
}
Bun.plugin({ name: "held-operation-generation", setup(build) {
  build.onLoad({ filter: /📤️turn-effects\/(operation-completions|🟦️)\.ts$/u }, args => {
    const contents = overlay.get(args.path); return contents ? { contents, loader: "ts" } : undefined;
  });
} });
const { OperationCompletionRegistry } = await import(root + "/operation-completions.ts");
const { ReservationTurnEffects } = await import(root + "/🟦️.ts");
const { encodeAppFrame, encodePackValue } = await import(resolve("🧰️framework/🛍️products/💻️os/🟦️.ts"));
const { BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION } = await import("@semio-tech/framework/browser-bundle/action-handoff");
const { TYPED_OPERATION_LANE_ARTIFACT, TYPED_OPERATION_LANE_TERMINAL } = await import("@semio-tech/framework-actor/wire-turn/turn-result");
await import(root + "/🧪️tests/operation-start.test.ts");
await import(root + "/🧪️tests/operation-completion.test.ts");
await import(root + "/🧪️tests/current-byte-ranges.test.ts");

const owner = { scope: { spaceId: "s", documentId: "d" }, verifiedSurfaceId: "v", appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION, activationGeneration: "2", instanceId: 0, surfaceRevision: 3, actionSequence: 7 } as const;
const started = { operationId: fixture.operation, generation: fixture.before };
const token = (generation: string, sequence = 1) => ({ receiver: 0, operation: BigInt(started.operationId), generation: BigInt(generation), sequence, attempt: 1 });
const bytes = (before: string, after: string) => new TextEncoder().encode(`{"generationBefore":${before},"generationAfter":${after}}`);
const page = (generation: string, lane: number, body = new Uint8Array()) => {
  const header = Buffer.alloc(30); header.writeBigUInt64LE(BigInt(started.operationId), 4); header.writeBigUInt64LE(BigInt(generation), 12); header.writeUInt32LE(1,20); header[24] = 1; header[25] = lane; header.writeUInt32LE(body.length,26);
  return Buffer.concat([Buffer.from("semio.typed-operation-page.v1\0"),header,body]);
};
const turn = (...frames: Uint8Array[]) => ({ status: { tag: "idle" }, effects: frames.map(payload => ({ tag: "send-message", val: { target: { tag: "shell", val: 0 }, payload } })) });
const startFrame = encodeAppFrame({ Invocation: { in_reply_to: 7, output: Array.from(encodePackValue(started)), diagnostics: [], ui_scope: [], history_patch: [], messages: [], mutations: Array.from(encodePackValue([])), inverse_group: Array.from(encodePackValue({ invocationId: `operation:${started.operationId}:${started.generation}`, mutations: [], inverseMutations: [] })) } });

test("the actual actor route joins start, acknowledged Store page, and terminal across the generation change", async () => {
  const child = {}, registry = new OperationCompletionRegistry(), effects = new ReservationTurnEffects({session:{child,operationCompletions:registry,localEffectTail:Promise.resolve(),localEffectFailure:null}} as never);
  const scope = {child:child as never,assertCurrent:()=>{}}, mode = {kind:"app-command",sequence:7,frames:0,commit:null,refusals:[],hostEffects:[],historyPatches:[],owner} as never;
  const first = await effects.routeTurnEffects(turn(startFrame),mode,undefined,scope); expect(first.publications).toBe(1);
  const read = registry.captureDocumentRead(child,BigInt(fixture.operation),BigInt(fixture.before)); expect(read?.active()).toBe(true);
  const receipt = await effects.routeTurnEffects(turn(page(fixture.after,TYPED_OPERATION_LANE_ARTIFACT,bytes(fixture.before,fixture.after))),"ordinary",undefined,scope);
  expect(read?.signal.aborted).toBe(true); expect(receipt.acknowledgements).toHaveLength(1);
  expect(registry.observe(child,token(fixture.after,2),{})).toBe(false);
  expect(registry.confirm({},receipt.acknowledgements[0] as object)).toBeUndefined();
  expect(registry.confirm(child,receipt.acknowledgements[0] as object)).toBeUndefined();
  expect(registry.captureDocumentRead(child,BigInt(fixture.operation),BigInt(fixture.after))?.active()).toBe(true);
  const terminal = await effects.routeTurnEffects(turn(page(fixture.after,TYPED_OPERATION_LANE_TERMINAL)),"ordinary",undefined,scope);
  expect(registry.confirm(child,terminal.acknowledgements[0] as object)).toBeUndefined();
  expect(registry.markPosted(child,{...owner,kind:"browser-actor-action-result",outcome:"guest-applied",started} as never)).toEqual({...owner,kind:"browser-actor-operation-completion",started});
  registry.close();
});

test("only an exact funded acknowledged owner transition advances; retirement refuses late pages", () => {
  const validate = new Ajv2020().compile({type:"object",required:["operation","before","after","cases"],properties:{operation:{type:"string"},before:{type:"string"},after:{type:"string"},cases:{type:"array",minItems:6}},additionalProperties:false}); expect(validate(fixture)).toBe(true);
  for (const row of fixture.cases) {
    const child = {}, registry = new OperationCompletionRegistry(), ack = {};
    registry.started(child,owner,started);
    const foreign = row.case === "foreign-child", retired = row.case === "retired";
    if (retired) registry.close();
    const before = row.case === "wrong-before" ? "1" : fixture.before, after = row.case === "wrong-after" ? "4" : fixture.after;
    try {
      const observed = registry.observeArtifact(foreign ? {} : child,token(fixture.after),ack,bytes(before,after));
      if (observed && row.case !== "unacknowledged") registry.confirm(child,ack);
    } catch { /* refused transition */ }
    const accepted = registry.observe(child,token(fixture.after,2),{});
    expect(accepted).toBe(row.accepted);
    registry.close();
  }
});

test("large generations remain exact and repeated Store publications advance only after their own acknowledgements", () => {
  const child = {}, registry = new OperationCompletionRegistry();
  const start = { operationId: "19", generation: "9007199254740993" };
  registry.started(child, owner, start);
  const at = (generation: string, sequence: number) => ({receiver:0,operation:19n,generation:BigInt(generation),sequence,attempt:1});
  const one = {}, two = {}, end = {};
  expect(registry.observeArtifact(child,at("9007199254740994",1),one,bytes(start.generation,"9007199254740994"))).toBe(true);
  expect(registry.captureDocumentRead(child,19n,9007199254740993n)).toBeUndefined();
  registry.confirm(child,one);
  expect(registry.observeArtifact(child,at("9007199254740995",2),two,bytes("9007199254740994","9007199254740995"))).toBe(true);
  expect(registry.confirm(child,one)).toBeUndefined();
  expect(registry.observe(child,at("9007199254740995",3),end)).toBe(false);
  registry.confirm(child,two);
  const reply = {...owner,kind:"browser-actor-action-result",outcome:"guest-applied",started:start} as never;
  expect(registry.markPosted(child,reply)).toBeUndefined();
  expect(registry.observe(child,at("9007199254740995",3),end)).toBe(true);
  expect(registry.confirm(child,end)).toEqual({...owner,kind:"browser-actor-operation-completion",started:start});
  expect(registry.confirm(child,end)).toBeUndefined();
  registry.close();
});
