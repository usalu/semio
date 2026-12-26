import { expect, test } from "bun:test";
import { createFlowSession, registerWasmBindingsV1, type FlowWasmSession } from "../🟦️.tsx";
import fixture from "./🔣️.json" with { type: "json" };

test("Flow mounts can retry a failed core initialization and share the recovered runtime", async () => {
  let initializers = 0;
  let sessions = 0;
  const unused = async (): Promise<never> => { throw new Error("unexpected engine"); };
  const retire = registerWasmBindingsV1({
    surface: unused,
    editor: unused,
    nodeGraph: unused,
    async flow() {
      return {
        core: { async default() { if (++initializers === 1) throw new Error(fixture.failure); } },
        browser: { async createFlowBrowserRuntime() { return { openSession: () => ({ sessionId: ++sessions }) as unknown as FlowWasmSession }; } },
      };
    },
  });
  const location = Object.getOwnPropertyDescriptor(globalThis, "location");
  if (!location) Object.defineProperty(globalThis, "location", { value: new URL("https://flow.test/"), configurable: true });
  try {
    const first = await Promise.allSettled([createFlowSession(), createFlowSession()]);
    expect(first).toEqual(Array.from({ length: 2 }, () => ({ status: "rejected", reason: new Error(fixture.failure) })));
    const recovered = await Promise.all([createFlowSession(), createFlowSession()]);
    expect(new Set([...recovered, await createFlowSession()]).size).toBe(fixture.sessions);
    expect(initializers).toBe(fixture.initializers);
    expect(sessions).toBe(fixture.sessions);
  } finally {
    retire();
    if (!location) Reflect.deleteProperty(globalThis, "location");
  }
});
