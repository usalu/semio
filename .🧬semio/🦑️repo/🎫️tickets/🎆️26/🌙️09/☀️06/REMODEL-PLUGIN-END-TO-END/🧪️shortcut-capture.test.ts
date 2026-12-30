import { expect, test } from "bun:test";
import isEqual from "lodash/isEqual";
import rows from "./🧫️shortcut-capture.json";
import { captureShortcutDispatchV1, inputActionWindowV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { captureWindowMountV1, reconcileWindowMountsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⌨️window-scope/mount.ts";

test("shortcuts retain their initiating program and window mount across delayed delivery", () => {
  for (const row of rows) {
    let mounts = reconcileWindowMountsV1(new Map(), new Set(row.mounted));
    const program = { pluginId: "p", appId: "a", instanceId: 7, spawnedId: null };
    const issue = captureShortcutDispatchV1((action: any) => action, program, row.initial, mounts);
    mounts = reconcileWindowMountsV1(row.replace ? new Map() : mounts, new Set(row.after));
    program.instanceId = 8;
    const action = issue({ controllerId: "editor", action: "pan", args: { x: 2 } });
    expect(isEqual(action.targetProgram, { pluginId: "p", appId: "a", instanceId: 7, spawnedId: null })).toBe(true);
    expect(action.args).toEqual({ x: 2 });
    expect(inputActionWindowV1(action, row.current)).toBe(row.initial);
    expect(captureWindowMountV1(() => mounts, row.initial, action.shortcutWindow?.mount)()).toBe(row.valid);
  }
});
