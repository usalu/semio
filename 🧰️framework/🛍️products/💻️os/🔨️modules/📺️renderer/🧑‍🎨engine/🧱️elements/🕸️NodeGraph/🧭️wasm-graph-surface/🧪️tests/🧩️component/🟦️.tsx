import { act, renderHook } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import type { NodeGraphScene } from "@semio-tech/framework";
import fixture from "./🔣️.json";

const synced: Uint8Array[] = [];
const engine = new Proxy({}, { get: (_target, name) => (name === "then" ? undefined : name === "syncFromScenePack" ? (bytes: Uint8Array) => void synced.push(bytes) : () => "{}") });
vi.mock("@semio-tech/framework-os/modules/renderer/engine/elements/WasmSessionLoader", () => ({ createGraphSession: async () => engine }));
const { useWindowInstanceIdState } = await import("../../🔶️window-instance-id/🟦️.tsx");

describe("node graph surface session", () => {
  it("keeps the canvas session attached while scenes change and hands the engine every scene", async () => {
    const view = renderHook(({ scene }) => useWindowInstanceIdState({ scene, onAction: () => {}, controllerId: "editor", surfaceId: fixture.surface }), { initialProps: { scene: fixture.scenes[0] as unknown as NodeGraphScene } });
    await act(async () => {});
    const { sessionFactory, onSessionReady } = view.result.current;
    expect(sessionFactory()).toBe(engine);
    act(() => onSessionReady(engine as never));
    const before = synced.length;
    view.rerender({ scene: fixture.scenes[1] as unknown as NodeGraphScene });
    await act(async () => {});
    expect(view.result.current.sessionFactory).toBe(sessionFactory);
    expect(view.result.current.onSessionReady).toBe(onSessionReady);
    expect(synced.length).toBe(before + 1);
  });
});
