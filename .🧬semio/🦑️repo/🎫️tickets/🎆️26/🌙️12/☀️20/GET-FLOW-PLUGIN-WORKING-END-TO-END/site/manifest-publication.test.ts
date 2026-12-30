import { expect, test } from "bun:test";
import { reduce } from "lodash";
import { ActivationRegistry, type ActivationRegistryOptions } from "@semio-tech/framework";
import { createManifestPublication } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/manifest-publication.ts";
import fixture from "./manifest-publication.json";

for (const example of fixture.cases) {
  test(example.name, () => {
    const publication = new Map<string, ReturnType<typeof createManifestPublication>>();
    const failures = new Set<string>();
    const registered: string[] = [];
    const released: string[] = [];
    const refused: number[] = [];
    const pluginId = "fixture";
    const activation = new ActivationRegistry({
      shardClient: {} as ActivationRegistryOptions["shardClient"],
      defaultBudget: { fuel: 1, wallMs: 1, memoryBytes: 1, uiNodes: 1, mailboxLen: 1, maxEffects: 1, maxPatchBytes: 1, maxFrames: 1 },
      maxResidentActors: 1,
    });
    const registry: Parameters<typeof createManifestPublication>[0] = {
      manifestFor: id => activation.manifestFor(id),
      replaceManifests(changes, removals) {
        const identities = changes.map(change => change.entry.moduleUrl);
        if (identities.some(identity => failures.has(identity))) throw new Error("fixture-registration-refused");
        const releases = activation.replaceManifests(changes, removals);
        registered.push(...identities);
        return releases.map((release, index) => () => {
          released.push(identities[index]!);
          release();
        });
      },
    };
    const visibility = example.operations.map(([operation, identity], index) => {
      if (operation === "prepare") {
        publication.set(identity, createManifestPublication(registry, { pluginId, moduleUrl: identity, caps: [] }));
      } else if (operation === "failRegistration") {
        failures.add(identity);
      } else {
        const owner = publication.get(identity)!;
        if (operation === "publish") {
          try { owner.publish(); } catch { refused.push(index); }
        } else if (operation === "beginDispose") {
          owner.beginDispose();
        } else {
          owner.release();
        }
      }
      return activation.manifestFor(pluginId)?.moduleUrl ?? null;
    });
    expect(visibility).toEqual(example.expected);
    expect(registered).toEqual(example.registered);
    expect(released).toEqual(example.released);
    expect(refused).toEqual(example.refused);

    const events = example.operations.map(([, identity], index) => ({ index, identity }));
    const independent = reduce(events, (trace: (string | null)[], { index, identity }) => {
      const previous = trace.at(-1) ?? null;
      const [operation] = example.operations[index];
      const firstPublication = operation === "publish" && example.registered.includes(identity)
        && !example.refused.includes(index)
        && !events.slice(0, index).some(event => event.identity === identity
          && example.operations[event.index][0] === "publish" && !example.refused.includes(event.index));
      trace.push(firstPublication ? identity : operation === "release" && previous === identity ? null : previous);
      return trace;
    }, []);
    expect(visibility).toEqual(independent);
  });
}
