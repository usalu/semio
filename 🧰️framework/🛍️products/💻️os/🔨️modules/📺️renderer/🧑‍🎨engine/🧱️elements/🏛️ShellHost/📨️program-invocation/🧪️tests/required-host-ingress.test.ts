import { expect, test } from "bun:test";
import fixture from "../../../../../../../../../🔨️modules/🛂️manifest/🧪️tests/🧫️fixtures/host-ingress-availability.json";
import { browserCommandHostIngressV1, commandHostIngressAvailableV1 } from "../required-host-ingress.ts";

test("the browser agrees with the neutral signed host capability vectors", () => {
  for (const row of fixture.cases) {
    expect(commandHostIngressAvailableV1(row.command, row.owner), row.name).toBe(row.available);
  }
});

test("discovery and dispatch use the current painted owner each time", () => {
  let active = true;
  const windows = new Map<string, unknown>();
  const address = { requiredHostIngress: "original-media" };
  const lookup = () => ({ current: () => active, identity: { windowKindId: "world" }, retained: { windows, actions: { crossOriginalMedia() {} } } });
  const available = () => commandHostIngressAvailableV1(address, browserCommandHostIngressV1(lookup));
  expect(available()).toBe(false);
  windows.set("other", {});
  expect(available()).toBe(false);
  windows.set("world", {});
  expect(available()).toBe(true);
  active = false;
  expect(available()).toBe(false);
  expect(browserCommandHostIngressV1(() => { throw Error("owner retired"); })).toBe(null);
});
