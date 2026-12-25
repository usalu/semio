// @vitest-environment node
import { describe, expect, it } from "vitest";
import { EXTERNAL_LINK_MAX_BYTES, EXTERNAL_LINK_NOTICES_V1, isExternalLinkV1, openExternalLinkV1 } from "../../🔗️external-link/🟦️.ts";
import fixture from "../🧫️fixtures/🔗️external-link/🔣️.json";

const platformAccepts = (address: string): boolean => {
  if (!URL.canParse(address)) return false;
  const url = new URL(address);
  return (url.protocol === "http:" || url.protocol === "https:") && url.hostname !== "" && url.username === "" && url.password === "";
};

describe("external link addresses", () => {
  it.each(fixture.addresses)("$id", (row) => {
    expect(isExternalLinkV1(row.address)).toBe(row.accepted);
    expect(platformAccepts(row.address)).toBe(row.accepted || ("stricterThanUrlParser" in row && row.stricterThanUrlParser === true));
  });

  it("counts the length limit in bytes", () => {
    const prefix = "https://example.com/";
    const fitting = prefix + "a".repeat(EXTERNAL_LINK_MAX_BYTES - prefix.length);
    expect(fixture.maximumBytes).toBe(EXTERNAL_LINK_MAX_BYTES);
    expect(isExternalLinkV1(fitting)).toBe(true);
    expect(isExternalLinkV1(`${fitting}a`)).toBe(false);
    expect(isExternalLinkV1(prefix + "ö".repeat(EXTERNAL_LINK_MAX_BYTES / 2))).toBe(false);
  });

  it("opens only accepted addresses, without an opener or a referrer", () => {
    const opened: string[][] = [];
    const open = (url: string, target: string, features: string) => opened.push([url, target, features]);
    expect(openExternalLinkV1("javascript:alert(1)", open)).toBe(false);
    expect(openExternalLinkV1("https://example.com/", open)).toBe(true);
    expect(opened).toEqual([["https://example.com/", "_blank", "noopener,noreferrer"]]);
  });

  it("states the fixture's notices in every language", () => {
    expect(EXTERNAL_LINK_NOTICES_V1).toEqual(fixture.notices);
  });
});
