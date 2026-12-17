import { expect, test } from "bun:test";
import { InputCommitLaneV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️commit-lane/🟦️.ts";

for (const order of ["publication-first", "completion-first"] as const) for (const stable of [true, false]) {
  test(`keyed rename ${stable ? "retains" : "changes"} its target with ${order}`, async () => {
    const owner = { active: true, subscribeRetirement: () => () => {} } as ConstructorParameters<typeof InputCommitLaneV1>[0];
    const lane = new InputCommitLaneV1(owner);
    const listeners = new Set<() => void>();
    let current = { target: stable ? "row-0" : "/info/extra/Custom", value: "Custom", revision: "1" };
    let complete!: (result: { kind: "applied"; inputSeq: number; commit: { operation: string; revision: string } }) => void;
    const result = lane.submit({ read: () => current, expected: "Renamed", active: () => true, subscribe: listener => { listeners.add(listener); return () => listeners.delete(listener); }, send: () => new Promise(resolve => { complete = resolve; }) });
    const publication = () => { current = { target: stable ? "row-0" : "/info/extra/Renamed", value: "Renamed", revision: "2" }; for (const listener of listeners) listener(); };
    const receipt = () => complete({ kind: "applied", inputSeq: 1, commit: { operation: "1", revision: "2" } });
    if (order === "publication-first") { publication(); receipt(); } else { receipt(); await Promise.resolve(); publication(); }
    if (stable) expect((await result).kind).toBe("applied");
    else await expect(result).rejects.toThrow("Input target changed");
    expect(listeners.size).toBe(0);
  });
}
