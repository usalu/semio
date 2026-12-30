import { expect, it } from "vitest";
import { captureWindowMountV1, reconcileWindowMountsV1 } from "../mount.ts";
import fixture from "./pane-mounts.json";

it("releases controls with their pane and rejects late input after the pane reopens", () => {
  let mounted: ReadonlyMap<string, symbol> = new Map();
  const live = new Set<string>();
  const issued = new Map<string, symbol>();
  for (const event of fixture.events) {
    if (event.admit !== undefined) live.add(event.admit);
    if (event.retire !== undefined) live.delete(event.retire);
    mounted = reconcileWindowMountsV1(mounted, live);
    if (event.issue !== undefined) issued.set(event.issue, mounted.get(event.window!)!);
    if (event.check !== undefined) {
      expect(captureWindowMountV1(() => mounted, event.window!, issued.get(event.check) ?? null)()).toBe(event.accepted);
    }
  }
});
