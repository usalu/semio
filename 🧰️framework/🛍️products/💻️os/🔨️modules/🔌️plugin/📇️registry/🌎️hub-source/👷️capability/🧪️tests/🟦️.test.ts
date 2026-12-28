/** 🧪️ Runs the authored worker against the shared probe schema and portable wire cases. */
import { expect, mock, test } from "bun:test";
import { runInNewContext } from "node:vm";
import { fileURLToPath } from "node:url";
import Ajv from "ajv";
import { PLUGIN_WORKER_CAPABILITY_V1, requirePluginStoreControllerV1 } from "../🟦️.ts";
import schema from "../../../../../../../../🔨️modules/🔌️plugin-module/🌎️hub-source/🧬️schema/🔣️.json" with { type: "json" };
import rows from "./🔣️.json" with { type: "json" };

test("only the exact capability probe answers on the first private port", async () => {
  const ajv = new Ajv({ strict: true });
  const probe = ajv.compile(schema.$defs.PluginModuleWorkerCapabilityV1), acknowledgement = ajv.compile({ type: "boolean", const: true });
  expect(probe(PLUGIN_WORKER_CAPABILITY_V1)).toBe(true);
  const result = await Bun.build({ entrypoints: [fileURLToPath(new URL("../../👷️service-worker/🟦️.ts", import.meta.url))], target: "browser", format: "iife",
    define: { "import.meta.env": "{}", "import.meta.url": JSON.stringify("https://cad.example/semio-update-worker.js") },
  });
  if (!result.success) throw new Error(result.logs.join("\n"));
  type WireEvent = { data: unknown; ports: { postMessage: (answer: boolean) => void }[] };
  const listeners = new Map<string, (event: WireEvent) => void>();
  const skipWaiting = mock(() => {}), claim = mock(() => {});
  runInNewContext(await result.outputs[0]!.text(), {
    TextEncoder, TextDecoder, URL, Uint8Array, skipWaiting, clients: { claim },
    addEventListener(type: string, receive: (event: WireEvent) => void) { listeners.set(type, receive); },
  });
  const receive = listeners.get("message");
  expect(receive).toBeDefined();
  for (const row of rows) {
    const first = mock((_answer: boolean) => {}), other = mock((_answer: boolean) => {});
    expect(probe(row.data)).toBe(row.valid);
    expect(row.answer.every(answer => acknowledgement(answer))).toBe(true);
    const ports = [{ postMessage: first }, { postMessage: other }].slice(0, row.ports);
    receive!({ data: structuredClone(row.data), ports });
    expect(first.mock.calls.flat()).toEqual(row.answer);
    expect(other).not.toHaveBeenCalled();
  }
  expect(skipWaiting).not.toHaveBeenCalled();
  expect(claim).not.toHaveBeenCalled();
});

test("admission requires the active root controller and its capability", async () => {
  const controller = { postMessage(message: string, ports: MessagePort[]) { ports[0]!.postMessage(message === PLUGIN_WORKER_CAPABILITY_V1); } };
  const registration = { active: controller };
  const store = { controller, ready: Promise.resolve(registration), getRegistration: async () => registration,
    register: async () => { throw new Error("must not replace root worker"); }, addEventListener() {}, removeEventListener() {} };
  expect(await requirePluginStoreControllerV1(store, "/worker.js", 1000)).toEqual({ registration, controller });
  await expect(requirePluginStoreControllerV1({ ...store, getRegistration: async () => ({ active: {} }) }, "/worker.js", 1000)).rejects.toThrow("not the active root worker");
});
