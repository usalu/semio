import { expect, test } from "bun:test";
import { createHubPluginSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/🟦️.ts";
import { requirePluginStoreControllerV1, PLUGIN_WORKER_CAPABILITY_V1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/👷️capability/🟦️.ts";

const worker = (ack: unknown) => ({
  postMessage(message: string, ports: MessagePort[]) {
    expect(message).toBe(PLUGIN_WORKER_CAPABILITY_V1);
    ports[0]!.postMessage(ack);
  },
});

function container(controller: unknown, existing: boolean) {
  const events = new EventTarget();
  const installed: string[] = [];
  let registration: { active: unknown } | undefined = existing ? { active: controller } : undefined;
  const host = {
    controller,
    ready: Promise.resolve(),
    getRegistration: async () => registration,
    async register(url: string) {
      installed.push(url);
      host.controller = worker(true);
      registration = { active: host.controller };
      events.dispatchEvent(new Event("controllerchange"));
      return registration;
    },
    addEventListener: events.addEventListener.bind(events),
    removeEventListener: events.removeEventListener.bind(events),
  };
  return { host, installed };
}

test("uses a compatible controller without installing a new root worker", async () => {
  const { host, installed } = container(worker(true), true);
  await requirePluginStoreControllerV1(host, "/wfc-worker.js", 100);
  expect(installed).toEqual([]);
});

test("installs the dedicated worker when the origin has no root registration", async () => {
  const { host, installed } = container(null, false);
  await requirePluginStoreControllerV1(host, "/wfc-worker.js", 100);
  expect(installed).toEqual(["/wfc-worker.js"]);
});

test("rejects a wrong acknowledgement within the deadline without replacing an existing worker", async () => {
  const { host, installed } = container(worker("true"), true);
  await expect(requirePluginStoreControllerV1(host, "/wfc-worker.js", 25)).rejects.toThrow("cannot serve verified plugin modules");
  expect(installed).toEqual([]);
});

test("includes unresolved registration and readiness in the same deadline", async () => {
  const { host, installed } = container(null, true);
  const unreadable = { ...host, getRegistration: () => new Promise<never>(() => {}) };
  await expect(requirePluginStoreControllerV1(unreadable, "/wfc-worker.js", 25)).rejects.toThrow("admission timed out");
  expect(installed).toEqual([]);
});

test("a later plugin action retries a transient worker registration failure", async () => {
  const { host } = container(null, false);
  let attempts = 0;
  const register = host.register.bind(host);
  host.register = async url => {
    attempts++;
    if (attempts === 1) throw new Error("temporarily unavailable");
    return register(url);
  };
  const serviceWorker = host;
  const registry = createHubPluginSource({
    hubMount: "/hub", origin: "http://localhost", storeWorkerUrl: "/wfc-worker.js", serviceWorker,
    caches: {} as Parameters<typeof createHubPluginSource>[0]["caches"],
    locks: {} as Parameters<typeof createHubPluginSource>[0]["locks"],
    onNotice: () => {},
  });
  const first = registry.ready();
  expect(registry.ready()).toBe(first);
  await expect(first).rejects.toThrow("temporarily unavailable");
  await registry.ready();
  await registry.ready();
  expect(attempts).toBe(2);
});
