import { describe, expect, it } from "bun:test";
import { createDocumentPictureTrackerV1 } from "../../../🖼️thumbnail/🌐️browser/🟦️.ts";
import { offerDrawnPictureV1 } from "../../../../🖼️IconRenderHost/🖨️drawn-picture/🟦️.ts";
import fixtures from "../../🧫️fixtures/🖼️thumbnail/🔣️.json" with { type: "json" };

const settle = async () => { for (let i = 0; i < 30; i++) await Promise.resolve(); };
const app = { id: "editor", io: { ports: fixtures.ports.find(row => row.output !== null)!.ports } } as never;
const handle = { exportAppMedia: async () => null } as never;

describe("departure thumbnail proof", () => {
  for (const scenario of ["matching", "successor", "revoked", "already kept"] as const) it(`uses only valid proof with ${scenario} head`, async () => {
    const previousWindow = Object.getOwnPropertyDescriptor(globalThis, "window");
    let due: (() => void) | undefined;
    Object.defineProperty(globalThis, "window", { configurable: true, value: { setTimeout: (run: () => void) => { due = run; return 1; }, clearTimeout: () => { due = undefined; } } });
    const head = { revision: 3 }, next = { revision: 4 }, old = new Uint8Array([9]), thumbnail = new Uint8Array(8);
    let current = head, stored = old, finish: (bytes: Uint8Array) => void = () => {}, paints = 0, owned = true;
    const calls: unknown[] = [];
    const store = {
      unpicturedRevision: async () => current.revision,
      savedSnapshot: async () => ({ head: current }),
      setThumbnailForHead: async (id: string, expected: typeof head, bytes: Uint8Array) => { calls.push([id, expected]); if (expected !== current) return false; stored = bytes; return true; },
      subscribe: () => {},
    };
    const track = createDocumentPictureTrackerV1({ snapshot: () => ({ activeId: "house" }), captureRevision: async () => () => owned }, async () => store as never,
      async () => ++paints === 1 ? new Promise(resolve => { finish = resolve; }) : thumbnail);
    const withdraw = offerDrawnPictureV1("7", "icon", `data:image/svg+xml,${encodeURIComponent(fixtures.pictures[0]!.svg!)}`);
    try {
      track("house", { instanceId: 7, app, handle });
      await settle();
      expect(due).toBeDefined();
      due!();
      await settle();
      expect(paints).toBe(1);
      if (scenario === "already kept") { finish(thumbnail); await settle(); }
      if (scenario === "successor") current = next;
      if (scenario === "revoked") owned = false;
      track("empty", null);
      await settle();
      if (scenario !== "already kept") finish(thumbnail);
      await settle();
      expect(calls).toEqual(scenario === "revoked" ? [] : [["house", head]]);
      expect(stored).toBe(scenario === "matching" || scenario === "already kept" ? thumbnail : old);
      if (scenario === "already kept") expect(paints).toBe(1);
    } finally {
      withdraw();
      if (previousWindow) Object.defineProperty(globalThis, "window", previousWindow);
      else Reflect.deleteProperty(globalThis, "window");
    }
  });

  it("retries the same saved revision after leaving and returning during export", async () => {
    const previousWindow = Object.getOwnPropertyDescriptor(globalThis, "window");
    let due: (() => void) | undefined, active = "house", finish: (value: { data: Uint8Array } | null) => void = () => {}, exports = 0;
    Object.defineProperty(globalThis, "window", { configurable: true, value: { setTimeout: (run: () => void) => { due = run; return 1; }, clearTimeout: () => { due = undefined; } } });
    const head = { revision: 3 }, calls: string[] = [], source = new TextEncoder().encode(fixtures.pictures[0]!.svg!);
    const store = { unpicturedRevision: async () => head.revision, savedSnapshot: async () => ({ head }), setThumbnailForHead: async (id: string, expected: typeof head) => { expect(expected).toBe(head); calls.push(id); return true; }, subscribe: () => {} };
    const exporter = { exportAppMedia: async () => { exports++; return exports === 1 ? new Promise(resolve => { finish = resolve; }) : { data: source }; } } as never;
    const track = createDocumentPictureTrackerV1({ snapshot: () => ({ activeId: active }), captureRevision: async () => () => true }, async () => store as never, async () => new Uint8Array(8));
    try {
      track("house", { instanceId: 7, app, handle: exporter });
      await settle(); due!(); await settle();
      expect(exports).toBe(1);
      track("house", { instanceId: 7, app, handle: exporter });
      await settle();
      expect(exports).toBe(1);
      active = "other"; track("other", { instanceId: 8, app, handle: exporter });
      active = "house"; track("house", { instanceId: 7, app, handle: exporter });
      await settle(); finish({ data: source }); await settle();
      expect(due).toBeDefined(); due!(); await settle();
      expect(exports).toBe(2);
      expect(calls).toEqual(["house"]);
    } finally {
      if (previousWindow) Object.defineProperty(globalThis, "window", previousWindow);
      else Reflect.deleteProperty(globalThis, "window");
    }
  });

  it("does not write an unverified drawn picture", async () => {
    const previousWindow = Object.getOwnPropertyDescriptor(globalThis, "window");
    Object.defineProperty(globalThis, "window", { configurable: true, value: { setTimeout: () => 1, clearTimeout: () => {} } });
    let writes = 0;
    const store = { unpicturedRevision: async () => 3, savedSnapshot: async () => ({ head: { revision: 3 } }), setThumbnailForHead: async () => { writes++; return true; }, subscribe: () => {} };
    const track = createDocumentPictureTrackerV1({ snapshot: () => ({ activeId: "house" }), captureRevision: async () => () => true }, async () => store as never, async () => new Uint8Array(8));
    const withdraw = offerDrawnPictureV1("7", "icon", `data:image/svg+xml,${encodeURIComponent(fixtures.pictures[0]!.svg!)}`);
    try {
      track("house", { instanceId: 7, app, handle });
      await settle();
      track("empty", null);
      await settle();
      expect(writes).toBe(0);
    } finally {
      withdraw();
      if (previousWindow) Object.defineProperty(globalThis, "window", previousWindow);
      else Reflect.deleteProperty(globalThis, "window");
    }
  });
});
