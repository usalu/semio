import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { awaitDescriptorReleaseReceiptV1, matchesStdioDescriptorReceiptV1 } from "./descriptor-launch-observation";
import roster from "../../../../../../../🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🔣️.json" with { type: "json" };
import cases from "./descriptor-launch-observation.cases.json";

test("descriptor publication waits for the launcher and requires a completed receipt", async () => {
  using db = new Database(":memory:");
  const oracle = db.query<{ state: string }, [string | null, number]>(`
    SELECT CASE WHEN ?2 THEN 'waiting'
      WHEN ?1 IS NOT NULL THEN 'completed'
      ELSE 'stopped' END AS state
  `);
  const command = "repo run workspace:components --output=stream -- describe " + roster.owners.map(owner => owner.id).join(" ") + " --profile prototype --snapshot-sources";
  for (const row of cases) {
    const observation = await awaitDescriptorReleaseReceiptV1("[components] running " + command + " (Ctrl+C)\n" + row.text, row.alive, id => Promise.resolve({ id, command, state: "finished", exitCode: 0 }));
    expect(observation.state).toBe(row.state);
    expect("run" in observation ? observation.run : null).toBe(row.run);
    expect(observation.state).toBe(oracle.get(row.run, Number(row.alive))?.state);
  }
});

test("release verifiers accept complete authored rosters in source and earlier order", () => {
  const ids = roster.owners.map(owner => owner.id);
  const command = (owners: readonly string[], profile = "prototype") =>
    "repo run workspace:components --output=stream -- describe " + owners.join(" ") + " --profile " + profile + " --snapshot-sources";
  for (const owners of [ids, [...ids].reverse()]) {
    expect(matchesStdioDescriptorReceiptV1(command(owners))).toBe(true);
    expect(matchesStdioDescriptorReceiptV1(command(owners).slice(0, 200))).toBe(true);
  }
  expect(matchesStdioDescriptorReceiptV1(command(ids, "release"))).toBe(false);
  expect(matchesStdioDescriptorReceiptV1(command(["another-plugin", ...ids.slice(1)]).slice(0, 200))).toBe(false);
  expect(matchesStdioDescriptorReceiptV1(command([ids[1]!, ...ids.slice(1)]).slice(0, 200))).toBe(false);
  expect(matchesStdioDescriptorReceiptV1(command(ids.slice(0, 3)))).toBe(false);
});
