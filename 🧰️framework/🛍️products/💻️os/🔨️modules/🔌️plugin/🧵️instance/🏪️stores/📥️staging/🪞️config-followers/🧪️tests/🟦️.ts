//! 🧪️ The shared follow scenarios replayed with immer's patches: an undo gives the earlier values back only while the
//! values the edit wrote are still there, a redo only while the restored ones are.
import { expect, test } from "bun:test";
import { applyPatches, enablePatches, produceWithPatches, type Patch } from "immer";
import fixture from "./🧫️fixtures/🔣️.json";

enablePatches();

type Config = Record<string, string>;
type Follow = { forward: Patch[]; inverse: Patch[]; before: Revisions; after: Revisions; restored: boolean };
type Revisions = Record<string, number>;

const holds = (config: Config, patches: Patch[]) => patches.every((patch) => config[patch.path[0] as string] === patch.value);
const unchanged = (revisions: Revisions, expected: Revisions) => Object.entries(expected).every(([field, revision]) => (revisions[field] ?? 0) === revision);

test("config follows the shared scenarios", () => {
  for (const { name, steps } of fixture.scenarios) {
    const people = new Map(fixture.people.map((who) => [who, { config: { ...fixture.initial } as Config, follows: new Map<string, Follow>(), revisions: {} as Revisions }]));
    let revision = 0;
    const written = (revisions: Revisions, fields: Config) => Object.fromEntries(Object.keys(fields).map((field) => [field, (revisions[field] = ++revision)]));
    for (const step of steps as { who: string; choose?: Config; edit?: string; sets?: Config; undo?: string; redo?: string; expect?: Config }[]) {
      const person = people.get(step.who)!;
      if (step.choose) {
        written(person.revisions, step.choose);
        person.config = { ...person.config, ...step.choose };
      }
      if (step.edit) {
        const [next, forward, inverse] = produceWithPatches(person.config, (draft) => void Object.assign(draft, step.sets));
        person.config = next;
        const earlier = person.follows.get(step.edit);
        const before = earlier?.before ?? Object.fromEntries(Object.keys(step.sets!).map((field) => [field, person.revisions[field] ?? 0]));
        const after = written(person.revisions, step.sets!);
        person.follows.set(step.edit, { forward, inverse: earlier?.inverse ?? inverse, before, after, restored: false });
      }
      const undone = step.undo ? person.follows.get(step.undo) : undefined;
      if (undone && (undone.restored = unchanged(person.revisions, undone.after) && holds(person.config, undone.forward))) {
        person.config = applyPatches(person.config, undone.inverse);
        Object.assign(person.revisions, undone.before);
      }
      const redone = step.redo ? person.follows.get(step.redo) : undefined;
      if (redone?.restored && unchanged(person.revisions, redone.before) && holds(person.config, redone.inverse)) {
        person.config = applyPatches(person.config, redone.forward);
        Object.assign(person.revisions, redone.after);
      }
      if (step.expect) expect(person.config, name).toMatchObject(step.expect);
    }
  }
});
