import { expect, it } from "vitest";
import isEqual from "lodash/isEqual";
import cases from "./cases.json";
import refresh from "./refresh.json";
import notification from "./tool-notification.json";
import { focusedProgramKeyV1, programInputsV1 } from "../../../../🪟️spawned-program/🟦️.ts";
import { createToolRegistersV1 } from "../../../../🎯️input-ledger/🟦️.ts";
import inputOwners from "../../../../../🐚️Shell/🧪️tests/⌨️wgpu-chord-example-role-parity/input-owner.json";
import { mountedProgramV1, programOfWindowV1 } from "../🟦️.ts";

it.each(cases)("resolves $window only in its mounted owner $owner", row => {
  const windows = ["board", "closed"].map(id => ({ id, windowKindId: id, bodyKey: id }));
  const program = mountedProgramV1({
    session: { app: { windowKinds: ["page", "closed"].map(id => ({ id, bodyKey: id })) } } as never,
    spawnedId: row.owner,
    extraInstances: [{ id: "page-2", windowKindId: "page" }],
    spawnedWindows: row.owner ? windows : null,
    mountedWindowIds: new Set(["page", "page-2", "unknown", "child::board", "child::missing", "gone::board"]),
  });
  const result = programOfWindowV1(row.window, program);
  expect(isEqual(result?.guestWindowId ?? null, row.expected)).toBe(true);
  expect(program.windows.map(window => window.id)).toEqual(row.owner ? ["board"] : ["page", "page-2"]);
});

it.each(inputOwners)("binds $window to instance $owner with space mode $space", row => {
  const guest = ["board", "board-2"].map(id => ({ id, windowKindId: "board", bodyKey: "board" }));
  const owners = [1, 2].flatMap(instanceId => {
    const program = mountedProgramV1({
      session: { instanceId, app: { controllerId: "test", windowKinds: [{ id: "page", bodyKey: "page" }] } } as never,
      spawnedId: instanceId === 2 ? "child" : null,
      extraInstances: [{ id: "page-2", windowKindId: "page" }],
      spawnedWindows: row.space ? guest : null,
      mountedWindowIds: new Set(["page", "page-2", "child::board", "child::board-2"]),
    });
    return programOfWindowV1(row.window, program) ? [instanceId] : [];
  });
  expect(isEqual(owners, row.owner === null ? [] : [row.owner])).toBe(true);
});

it.each(refresh.cases)("refreshes only instance $instanceId and its $window utility", row => {
  const identity = { pluginId: "puzzle", appId: "board" };
  const tools = createToolRegistersV1();
  tools.forApp(focusedProgramKeyV1({ ...identity, instanceId: 1, spawnedId: null })).write("fill", null);
  tools.forApp(focusedProgramKeyV1({ ...identity, instanceId: 2, spawnedId: "child" })).write("solve", null);
  const owner = { ...identity, instanceId: row.instanceId, spawnedId: row.spawnedId };
  const view = programInputsV1(owner, refresh.windows.map(id => ({ id })), tools, refresh.utilities, row.window);
  expect(isEqual(view.activeUtilityByWindowId, row.map)).toBe(true);
  expect(view.activeToolId ?? null).toBe(row.tool);
  expect(view.activeUtilityId ?? null).toBe(row.utility);
});

it.each(notification.cases)("uses only the live focused pane for a Tool notification ($owner $browserFocus)", row => {
  const spawnedId = row.owner === "detached" ? "child" : null;
  const windows = row.open.map(id => ({ id, windowKindId: "main", bodyKey: "main" }));
  const program = mountedProgramV1({
    session: { app: { windowKinds: [{ id: "main", bodyKey: "main" }] } } as never,
    spawnedId, extraInstances: windows, spawnedWindows: windows,
    mountedWindowIds: new Set(windows.map(window => spawnedId ? `${spawnedId}::${window.id}` : window.id)),
  });
  const guest = row.browserFocus === null ? undefined : programOfWindowV1(row.browserFocus, program);
  expect(guest?.guestWindowId ?? null).toBe(row.expected);
});
