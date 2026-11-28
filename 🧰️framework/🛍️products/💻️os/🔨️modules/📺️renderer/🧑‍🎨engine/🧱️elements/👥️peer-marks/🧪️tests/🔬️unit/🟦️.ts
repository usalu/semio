import { describe, expect, it } from "vitest";
import { peerMarksByTargetV1, type PeerMarkSourceV1 } from "../../🟦️.ts";
import fixture from "../🧫️fixtures/🔣️.json" with { type: "json" };

const roster = fixture.roster as unknown as readonly PeerMarkSourceV1[];
const summary = (locale: "en" | "de") => Object.fromEntries(Object.entries(peerMarksByTargetV1(roster, fixture.me, fixture.domain, locale)).map(([id, marks]) => [id, marks.map((mark) => [mark.kind, mark.actor, mark.description])]));

describe("peer marks of one interaction domain", () => {
  for (const locale of ["en", "de"] as const) {
    it(`derives the localized selection and hover marks of the other peers (${locale})`, () => {
      expect(summary(locale)).toEqual(fixture.expected[locale]);
    });
  }

  it("takes the palette slot and the theme colour variable of the peer", () => {
    const [first] = peerMarksByTargetV1(roster, fixture.me, fixture.domain, "en")["beam-a"];
    expect([first.slot, first.color]).toEqual([2, "var(--presence-2)"]);
  });

  it("marks nothing without a local actor, without a domain or for a domain nobody uses", () => {
    expect(peerMarksByTargetV1(roster, null, fixture.domain, "en")).toEqual({});
    expect(peerMarksByTargetV1(roster, fixture.me, undefined, "en")).toEqual({});
    expect(peerMarksByTargetV1(roster, fixture.me, "unused", "en")).toEqual({});
  });

  it("drops a peer's mark when the peer leaves the roster", () => {
    expect(peerMarksByTargetV1(roster.filter((peer) => peer.actor !== "ada"), fixture.me, fixture.domain, "en")).toEqual({ "beam-a": [expect.objectContaining({ actor: "bo", kind: "hover" })] });
  });
});
