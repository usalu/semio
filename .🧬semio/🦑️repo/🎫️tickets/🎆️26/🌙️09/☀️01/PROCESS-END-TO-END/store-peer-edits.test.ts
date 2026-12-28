import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { announceStoredPeerEdits, coverPeerEdits, notePeerEdits, releaseStoredPeerEdits } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🤝️peer-edits/🟦️.ts";
import fixture from "./store-peer-edits-fixture.json" with { type: "json" };

test("only edits within the captured archive witness are announced and settled", () => {
  const oracle = new Database(":memory:");
  const statements = oracle.query("select value from json_each(?1) union select value from json_each(?2) order by value");
  const expected = statements.values(JSON.stringify(fixture.own), JSON.stringify(fixture.before)).flat();
  const messages: { kind: string; ids: readonly string[] }[] = [];
  const writer = { peerEdits: new Set<string>(), channel: { postMessage: (message: typeof messages[number]) => messages.push(message) } };
  const batch = fixture.own.map(id => ({ id })) as Parameters<typeof coverPeerEdits>[1];
  notePeerEdits(writer, fixture.before);
  coverPeerEdits(writer, batch);
  notePeerEdits(writer, fixture.after);
  coverPeerEdits(writer, batch);
  announceStoredPeerEdits(writer, batch);
  expect(messages).toHaveLength(1);
  expect([...messages[0]!.ids].sort()).toEqual(expected);
  expect([...writer.peerEdits]).toEqual(fixture.after);
  const local = fixture.local.map(id => ({ id })) as Parameters<typeof releaseStoredPeerEdits>[0]["pendingMutations"];
  const follower = { pendingMutations: local, followedPeer: true, follows: () => false, peerEdits: new Set([...fixture.before, ...fixture.after]) };
  expect(releaseStoredPeerEdits(follower, ["own", 5])).toEqual([]);
  expect([...follower.peerEdits]).toEqual([...new Set([...fixture.before, ...fixture.after])]);
  expect(releaseStoredPeerEdits(follower, messages[0]!.ids).map(envelope => envelope.id)).toEqual(fixture.released);
  expect([...follower.peerEdits]).toEqual(fixture.after);
  expect(releaseStoredPeerEdits({ ...follower, followedPeer: false }, messages[0]!.ids)).toEqual([]);
  oracle.close();
});
