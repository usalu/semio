import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION } from "@semio-tech/framework/browser-bundle/action-handoff";
import { BrowserActorPublicationUnconfirmedV1, publishAcknowledgedInputV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛫️spawned-session/🟢️request-service-operation/publication.ts";
import fixture from "./raster-actor-publication.json";

test("the neutral fixture agrees with the independent SQLite settlement law", () => {
  using sqlite = new Database(":memory:");
  const settlement = sqlite.query<{ releaseCount: number }, [string, string, string]>(
    "SELECT CASE WHEN ? = 'thrown' OR (? = 'unavailable' AND ? <> 'rejected') THEN 1 ELSE 0 END AS releaseCount",
  );
  expect(fixture.map(row => settlement.get(row.reply, row.reply, row.outcome)?.releaseCount)).toEqual(fixture.map(row => row.releaseCount));
});

for (const row of fixture) test(`an acknowledged Raster turn with outcome ${row.outcome} and a ${row.reply} publication settles once`, async () => {
  const result: Parameters<typeof publishAcknowledgedInputV1>[1] = {
    scope: { spaceId: "local", documentId: "image" }, verifiedSurfaceId: "raster", appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION,
    activationGeneration: "1", instanceId: 1, surfaceRevision: 1, actionSequence: 1,
    kind: "browser-actor-action-result", outcome: row.outcome === "rejected" ? "rejected" : "guest-applied",
    mutationCount: 0, commit: null, hostEffects: [], historyPatches: [],
  };
  const released: unknown[] = [], acknowledgments: unknown[] = [];
  let attempts = 0;
  let failure: unknown;
  const declined = new Error("renderer declined");
  try {
    await publishAcknowledgedInputV1({ releaseOperationCompletion: reply => { released.push(reply); return true; }, acknowledgePublication: (reply, status) => { acknowledgments.push([reply, status]); return true; } }, result, async () => {
      attempts++;
      if (row.reply === "thrown") throw declined;
      return row.reply === "applied" ? "applied" : "unavailable";
    });
  } catch (error) {
    failure = error;
  }
  expect(attempts).toBe(1);
  expect(released).toEqual(Array.from({ length: row.releaseCount }, () => result));
  expect(acknowledgments).toEqual([[result, row.acknowledged]]);
  if (row.unconfirmed) {
    expect(failure).toBeInstanceOf(BrowserActorPublicationUnconfirmedV1);
    expect((failure as Error).cause).toBe(row.reply === "thrown" ? declined : undefined);
  } else expect(failure).toBeUndefined();
});
