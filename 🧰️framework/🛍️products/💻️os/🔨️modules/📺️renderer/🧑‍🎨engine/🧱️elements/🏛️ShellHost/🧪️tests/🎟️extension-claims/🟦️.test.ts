/** 🎟️ Session claims over the shared fixture: stamps, fire-and-forget routing, release on close and bounded stores. */
import { describe, expect, it } from "bun:test";
import { EXTENSION_CLAIMS_CAPABILITY, ExtensionSessions, extensionReleaseRequest, extensionSession, stampExtensionSession } from "../../../../../../../../../🔨️modules/🎠️kernel/🔀️extension-routing/🟦️.ts";
import fixture from "../🧫️fixtures/🔣️extension-claims.json";

/** 📒️ The reference ledger the Rust `ExtensionClaimLedger` is held to. */
class Store {
  objects = new Set<string>();
  private readonly held = new Map<string, Set<string>>();
  private readonly pending = new Map<string, Set<string>>();
  make(session: string, handle: string): void {
    if (!this.pending.has(session)) this.pending.set(session, new Set(this.objects));
    this.objects.add(handle);
  }
  claim(request: string): void {
    const { session, handles } = JSON.parse(request) as { session: string; handles: string[] };
    this.pending.delete(session);
    if (handles.length) this.held.set(session, new Set(handles));
    else this.held.delete(session);
    for (const object of this.objects) {
      if (![...this.held.values()].some((held) => held.has(object)) && ![...this.pending.values()].some((before) => !before.has(object))) this.objects.delete(object);
    }
  }
}

describe("extension session claims", () => {
  it("stamps session capabilities and leaves the others alone", () => {
    expect(EXTENSION_CLAIMS_CAPABILITY).toBe(fixture.capability);
    for (const row of fixture.stamps) {
      const stamped = stampExtensionSession(row.capability, row.request, extensionSession(row.plugin, row.instance));
      expect(stamped).toBe(row.stamped);
      expect(() => JSON.parse(stamped)).not.toThrow();
    }
    expect(extensionReleaseRequest("flow#7")).toBe(fixture.release);
  });

  it("reaches every extension of a session with claims and once more on close", async () => {
    const sessions = new ExtensionSessions();
    const heard: string[] = [];
    for (const [session, extensionId] of fixture.reached) sessions.note(session!, extensionId!, async (capability, request) => { heard.push(`${extensionId} ${capability} ${request}`); });
    expect(sessions.targets("flow#7")).toEqual(fixture.targets);
    await sessions.notify("flow#7", "", EXTENSION_CLAIMS_CAPABILITY, `{"handles":["h"]}`);
    expect(heard).toEqual(fixture.targets.map((target) => `${target} extension.claims {"session":"flow#7","handles":["h"]}`));
    heard.length = 0;
    await sessions.close("flow#7");
    await sessions.close("flow#7");
    expect(heard).toEqual(fixture.targets.map((target) => `${target} extension.claims ${fixture.release}`));
    expect(sessions.targets("flow#8")).not.toEqual([]);
  });

  it("keeps two sessions bounded, deletes nothing live and frees a closed session's share", async () => {
    const sessions = new ExtensionSessions();
    const store = new Store();
    const shown = new Map<string, string>();
    for (const session of fixture.ledger.sessions) sessions.note(session, "draw", async (_capability, request) => store.claim(request));
    const claim = (session: string) => sessions.notify(session, "", EXTENSION_CLAIMS_CAPABILITY, JSON.stringify({ handles: [shown.get(session)] }));
    for (let change = 0; change < fixture.ledger.changes; change += 1) {
      for (const session of fixture.ledger.sessions) {
        const made = `${session}:${change}`;
        store.make(session, made);
        const other = fixture.ledger.sessions.find((entry) => entry !== session)!;
        if (shown.has(other)) {
          await claim(other);
          expect(store.objects.has(made)).toBe(true);
        }
        shown.set(session, made);
        await claim(session);
        for (const live of shown.values()) expect(store.objects.has(live)).toBe(true);
        expect(store.objects.size).toBeLessThanOrEqual(fixture.ledger.maximumKept);
      }
    }
    for (const [closed, session] of fixture.ledger.sessions.entries()) {
      await sessions.close(session);
      expect(store.objects.size).toBe(fixture.ledger.sessions.length - closed - 1);
    }
  });
});
