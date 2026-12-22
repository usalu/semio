/** 🧪️ The order of a reopening under the hub actor: the document always belongs to a live instance and exactly one instance survives. */
import { describe, expect, test } from "bun:test";
import { createInstanceUnderActorV1, hubActorConnectingTextV1, hubActorOfInstanceV1, reopenUnderHubActorV1, type HubActorReopeningPortV1 } from "../🟦️.ts";
import corpus from "./🧫️fixtures/🔣️.json";

type Row = { name: string; under: string | null; steps: string[]; trace: string[]; actorOfSuccessor: string | null; staleAfter?: string; failAt?: string; refusal?: string };

describe("hub actor", () => {
  for (const [index, row] of (corpus.cases as Row[]).entries()) test(row.name, async () => {
    const trace: string[] = [], ids = [corpus.predecessor, corpus.successor];
    let live = true;
    const step = (verb: string, text: string): void => { trace.push(text); if (row.staleAfter === verb) live = false; if (row.failAt === verb) throw new Error(`${verb} failed`); };
    const handle = {
      pluginId: `hub-actor-${index}`,
      createApp: async (appId: string, actor?: string) => { step("create", `create ${appId} ${actor ?? "local"}`); return ids.shift()!; },
      readAppDocumentArchive: async (id: number) => { step("read", `read ${id}`); return { of: id }; },
      loadAppDocumentArchive: async (id: number, archive: unknown) => { expect(archive).toEqual({ of: corpus.predecessor }); step("load", `load ${id}`); },
    } as unknown as HubActorReopeningPortV1["handle"];
    expect(await createInstanceUnderActorV1(handle, corpus.appId, row.under ?? undefined)).toBe(corpus.predecessor);
    expect(hubActorOfInstanceV1(handle, corpus.predecessor)).toBe(row.under ?? undefined);
    live = true;
    trace.length = 0;
    const port: HubActorReopeningPortV1 = {
      handle, appId: corpus.appId, instanceId: corpus.predecessor, current: () => live,
      adopt: (id) => { trace.push(`adopt ${id}`); }, publish: async () => { trace.push("publish"); }, destroy: async (id) => { trace.push(`destroy ${id}`); },
    };
    const reopening = reopenUnderHubActorV1(port, corpus.actor);
    if (row.refusal !== undefined) await expect(reopening).rejects.toThrow(row.refusal);
    else for (const decision of row.steps) await (await reopening)![decision as "commit" | "rollback"]();
    if (row.trace.length === 0) expect(await reopening).toBeNull();
    expect(trace).toEqual(row.trace);
    expect(hubActorOfInstanceV1(handle, corpus.successor)).toBe(row.actorOfSuccessor ?? undefined);
  });

  test("the waiting notice exists in both languages", () => {
    expect(new Set(["en", "de"].map(hubActorConnectingTextV1)).size).toBe(2);
  });
});
