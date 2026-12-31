import { expect, test } from "bun:test";
import equal from "fast-deep-equal/es6";
import { pendingMeshSlotV1, showPendingMeshV1 } from "../🟦️.ts";
import fixture from "./ownership.json";

test("pending mesh ownership isolates shells, windows and mounts and retires only its exact publication", () => {
  const shell = {};
  const owner = { shell, ...fixture.owner };
  const slot = pendingMeshSlotV1(owner);
  const notifications: (string | null)[] = [];
  const stop = slot.subscribe(() => notifications.push(slot.read()?.name ?? null));
  const [first, next, other] = fixture.names.map(name => new File([""], name));
  const dropFirst = showPendingMeshV1(owner, first);
  const dropOther = showPendingMeshV1({ ...owner, shell: {} }, other);
  const dropNext = showPendingMeshV1(owner, next);
  dropFirst();
  expect(slot.read()).toBe(next);
  for (const change of fixture.different) expect(pendingMeshSlotV1({ ...owner, ...change }).read()).toBeNull();
  dropOther();
  dropNext();
  dropNext();
  stop();
  expect(slot.read()).toBeNull();
  expect(equal(notifications, fixture.notifications)).toBe(true);
});
