import { describe, expect, it } from "vitest";
import { interactionDomainSelectionV1, registerInteractionSelectionPortV1, subscribeInteractionSelectionV1 } from "./🟦️.ts";

const port = (ids: readonly string[] | null) => {
  const listeners = new Set<() => void>();
  return { listeners, port: { subscribe: (listener: () => void) => (listeners.add(listener), () => listeners.delete(listener)), selection: () => ids } };
};

describe("interaction selection port", () => {
  it("reads null until a port is registered and again once it is retired", () => {
    expect(interactionDomainSelectionV1("elements")).toBeNull();
    const retire = registerInteractionSelectionPortV1(port(["a"]).port);
    expect(interactionDomainSelectionV1("elements")).toEqual(["a"]);
    retire();
    expect(interactionDomainSelectionV1("elements")).toBeNull();
  });

  it("notifies a tree subscribed before the port, and forwards the port's own changes", () => {
    let calls = 0;
    const stop = subscribeInteractionSelectionV1(() => (calls += 1));
    const source = port(["a"]);
    const retire = registerInteractionSelectionPortV1(source.port);
    expect(calls).toBe(1);
    source.listeners.forEach((listener) => listener());
    expect(calls).toBe(2);
    retire();
    stop();
    expect(source.listeners.size).toBe(0);
  });
});
