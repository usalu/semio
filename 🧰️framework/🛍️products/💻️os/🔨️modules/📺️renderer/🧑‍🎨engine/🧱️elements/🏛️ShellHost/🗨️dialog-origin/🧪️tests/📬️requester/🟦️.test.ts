import { expect, test } from "bun:test";
import { shellDialogOriginV1, shellEffectOwnerIsCurrentV1, shellRequesterOwnerV1, type ShellDialogSessionV1 } from "../../🟦️.ts";
import fixtures from "./🧫️fixtures/🔣️.json" with { type: "json" };

const session = (key: string): ShellDialogSessionV1 => {
  const [pluginId, instanceId] = key.split(":") as [string, string];
  return { pluginId, instanceId: Number(instanceId), app: { id: pluginId, controllerId: pluginId } };
};
const origin = (key: string, mount: string) => shellDialogOriginV1(session(key), [{ session: session(key), runtimeKey: mount, clientInstanceId: mount }]);

for (const row of fixtures.cases) test(row.name, () => {
  const requested = { presentation: origin("flow:1", "m1"), source: origin("flow:1", "m1"), inputSeq: 7 };
  const now = { presentation: origin(row.primary, "p"), source: origin("flow:1", row.mounted), inputSeq: null };
  const owner = shellRequesterOwnerV1(requested, now);
  const spawned = row.spawned.map((key) => ({ pluginId: session(key).pluginId, appId: session(key).app.id, instanceId: session(key).instanceId }));
  expect(shellEffectOwnerIsCurrentV1(owner, { presentation: now.presentation, mounted: now.source, primary: session(row.primary), spawned })).toBe(row.delivered);
  if (row.primary !== "flow:1") expect(shellEffectOwnerIsCurrentV1(requested, { presentation: now.presentation, mounted: now.source, primary: session(row.primary), spawned })).toBe(false);
});
