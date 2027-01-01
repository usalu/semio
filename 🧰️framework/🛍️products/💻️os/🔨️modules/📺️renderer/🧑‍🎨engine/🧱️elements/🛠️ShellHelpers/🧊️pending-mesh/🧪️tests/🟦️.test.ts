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


test("one failed observer cannot strand a publication or block healthy windows", () => {
  const owner = { shell: {}, ...fixture.owner };
  const slot = pendingMeshSlotV1(owner);
  const observations: (string | null)[] = [];
  slot.subscribe(() => { throw new Error("observer broke"); });
  slot.subscribe(() => observations.push(slot.read()?.name ?? null));
  const drop = showPendingMeshV1(owner, new File([], fixture.names[0]!));
  drop();
  expect(equal(observations, fixture.publicationRaces.throwingObserver)).toBe(true);
});

test("re-running a retired unsubscribe cannot detach a recreated slot", () => {
  const owner = { shell: {}, ...fixture.owner };
  const slot = pendingMeshSlotV1(owner);
  const observations: (string | null)[] = [];
  const stop = slot.subscribe(() => { throw new Error("retired observer"); });
  stop();
  slot.subscribe(() => observations.push(slot.read()?.name ?? null));
  stop();
  const drop = showPendingMeshV1(owner, new File([], fixture.names[1]!));
  drop();
  expect(equal(observations, fixture.publicationRaces.retiredWindow)).toBe(true);
});

test("replacement during notification tells later observers only about the newest mesh", () => {
  const owner = { shell: {}, ...fixture.owner };
  const slot = pendingMeshSlotV1(owner);
  const [first, next] = fixture.names.map(name => new File([], name));
  const observations: (string | null)[] = [];
  let dropNext = () => {};
  slot.subscribe(() => {
    if (slot.read() === first) dropNext = showPendingMeshV1(owner, next!);
  });
  slot.subscribe(() => observations.push(slot.read()?.name ?? null));
  const dropFirst = showPendingMeshV1(owner, first!);
  dropFirst();
  dropNext();
  expect(equal(observations, fixture.publicationRaces.replacementDuringNotification)).toBe(true);
});

test("subscriptions with identical listeners retain separate owners", () => {
  const owner = { shell: {}, ...fixture.owner };
  const slot = pendingMeshSlotV1(owner);
  const observations: (string | null)[] = [];
  const listener = () => { observations.push(slot.read()?.name ?? null); };
  const stopFirst = slot.subscribe(listener);
  const stopSecond = slot.subscribe(listener);
  const drop = showPendingMeshV1(owner, new File([], fixture.names[0]!));
  stopFirst();
  drop();
  stopSecond();
  expect(equal(observations, fixture.publicationRaces.identicalListeners)).toBe(true);
});
