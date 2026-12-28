import { expect, it } from "vitest";
import { interactionTargetV1 } from "../../🪟️spawned-program/interaction-target.ts";
import { retiredBindingsV1 } from "../../../🐚️Shell/🗃️state-shapes/program-owner.ts";
import { windowKeyRetiredV1, ownedByReplacedInstanceV1, staleAfterReplacementV1 } from "../../../🐚️Shell/🗃️state-shapes/🟦️.ts";
import law from "../../../🌐️World3dHost/🧪️tests/🧩️component/overlay-roots.json";

const session = (instanceId: number) => ({ pluginId: "p", app: { id: "editor" }, instanceId });
const spawned = law.programs.map((id, index) => ({ pluginId: "p", appId: "editor", instanceId: index + 2, id }));
it.each(law.outputs)("addresses the live publisher $instance at $addressed with output $published", row => {
  expect(interactionTargetV1(session(1), spawned, session(row.instance), row.addressed ?? undefined, row.published ?? undefined)).toEqual(row.target);
});

it.each(law.retirement)("retires only the owner $removed of $window", ({ removed, window, cleared }) => {
  const roster = law.programs;
  const retired = { programIds: [removed], windowIds: [], roster };
  const replaced = { programId: removed, liveWindowIds: [], roster };
  expect(windowKeyRetiredV1(window, retired)).toBe(cleared);
  expect(ownedByReplacedInstanceV1(window, replaced)).toBe(cleared);
  expect(staleAfterReplacementV1(window, replaced)).toBe(cleared);
  expect(staleAfterReplacementV1(window, { ...replaced, liveWindowIds: [window] })).toBe(false);
  expect(windowKeyRetiredV1(window, { ...retired, windowIds: [window] })).toBe(true);
});

it.each(law.replacement)("checks the full binding on replacement $change", ({ change, expired }) => {
  const [first, second] = spawned;
  expect(retiredBindingsV1(spawned, [second, { ...first, ...change }])).toEqual(expired ? [first] : []);
  expect(retiredBindingsV1(spawned, [second])).toEqual([first]);
});
