/** 🗺️ The address of the site: every page has a hash route that parses back to itself, and the simulator's shareable state — setup, view, layout and decisions — survives a round trip through the URL.
 * The query is read back with the platform's `URLSearchParams` as the independent implementation.
 * @see ./🥒️.feature
 * @see ../../🎯️targets/⚛️react/🔨️modules/🗺️routing/🟦️.ts */
import { expect, it } from "vitest";
import { CHOICES_CODEC, type RallyChoices, type Setup } from "../../🎯️targets/⚛️react/🔨️modules/🔌️library/🟦️.ts";
import { parseAddress, parseSimulatorQuery, routePath, simulatorHash, type Route } from "../../🎯️targets/⚛️react/🔨️modules/🗺️routing/🟦️.ts";

const ROUTES: readonly Route[] = [
  { page: "home" },
  { page: "simulator" },
  { page: "systems" },
  { page: "systems", discipline: "beach" },
  { page: "techniques" },
  { page: "technique", id: "serve-jump-float" },
  { page: "rules" },
  { page: "rules", discipline: "indoor", id: "overlap-receiving-team" },
  { page: "lessons" },
  { page: "lessons", id: "role-oh1" },
  { page: "glossary" },
  { page: "glossary", term: "side-out" },
  { page: "settings" },
];

it.each(ROUTES.map((route) => [routePath(route), route] as const))("parses %s back to its route", (hash, route) => {
  expect(parseAddress(hash).route).toEqual(route);
});

it("treats an unknown or empty hash as the home page", () => {
  for (const hash of ["", "#", "#/", "#/nowhere"]) expect(parseAddress(hash).route).toEqual({ page: "home" });
  expect(parseAddress("#/nowhere").route).toEqual({ page: "home" });
});

const SETUPS: readonly Setup[] = [
  { discipline: "indoor", net: "men", role: "S", rotation: 1, serving: false, bestOf: 1 },
  { discipline: "indoor", net: "men", role: "OH2", rotation: 4, serving: true, bestOf: 5 },
  { discipline: "indoor", net: "men", role: "L", rotation: 6, serving: false, bestOf: 3 },
  { discipline: "beach", net: "men", role: "P1", rotation: 1, serving: true, bestOf: 1 },
  { discipline: "beach", net: "men", role: "P2", rotation: 2, serving: false, bestOf: 3 },
];
const COMMANDS: readonly RallyChoices[] = [
  { winner: "us", attackOutcome: "kill" },
  { winner: "them", serveTechnique: "serve-jump-float", attackOutcome: "kill" },
  { winner: "us", serveTechnique: "serve-float", receptionQuality: "good", setChoice: "pipe", attackOutcome: "kill" },
  { winner: "them", receptionQuality: "poor", setChoice: "quick", attackOutcome: "dug" },
  { winner: "us", serveTechnique: "serve-jump-topspin", attackOutcome: "ace" },
  { winner: "them", attackOutcome: "serve-error" },
];

it.each(SETUPS)("round-trips the session of %o through the address", (setup) => {
  const hash = simulatorHash({ setup, view: "end-line", layout: "split", commands: COMMANDS });
  const query = parseSimulatorQuery(new URLSearchParams(hash.split("?")[1]));
  expect(query).toEqual({ setup, view: "end-line", layout: "split", commands: COMMANDS });
  expect(parseAddress(hash).route).toEqual({ page: "simulator" });
  const platform = new URL(`https://volleyball.example${hash.slice(1)}`);
  expect(platform.searchParams.get("d")).toBe(setup.discipline);
  expect(platform.searchParams.get("log")?.split("~").length).toBe(COMMANDS.length);
});

it("retains an explicit automatic layout and leaves out absent values", () => {
  expect(simulatorHash({ setup: null, commands: [] })).toBe("#/simulator");
  expect(parseSimulatorQuery(new URLSearchParams(simulatorHash({ setup: SETUPS[0]!, layout: "auto", commands: [] }).split("?")[1])).layout).toBe("auto");
});

it("ignores a damaged query instead of failing", () => {
  const query = parseSimulatorQuery(new URLSearchParams("d=indoor&r=ZZ&s=99&sv=1&b=9&v=sideways&l=cube&log=u....a~u.f.g.o.k~x.y.z~t.q~~t..k"));
  expect(query.view).toBeUndefined();
  expect(query.layout).toBeUndefined();
  expect(query.setup).toEqual({ discipline: "indoor", net: null, role: "S", rotation: 1, serving: true, bestOf: 1 });
  expect(query.commands).toEqual([{ winner: "us", attackOutcome: "ace" }, { winner: "us", serveTechnique: "serve-float", receptionQuality: "good", setChoice: "outside", attackOutcome: "kill" }]);
});

it("repairs a role that does not belong to the discipline", () => {
  expect(parseSimulatorQuery(new URLSearchParams("d=beach&r=OH1&s=1&sv=0")).setup).toEqual({ discipline: "beach", net: null, role: "P1", rotation: 1, serving: false, bestOf: 1 });
  expect(parseSimulatorQuery(new URLSearchParams("d=indoor&r=P2&s=3&sv=0")).setup).toEqual({ discipline: "indoor", net: null, role: "S", rotation: 3, serving: false, bestOf: 1 });
  expect(parseSimulatorQuery(new URLSearchParams("d=beach&r=P1&s=5&sv=0")).setup?.rotation).toBe(1);
});

it("carries the net height of the setup and leaves it unset without one: there is no default", () => {
  expect(parseSimulatorQuery(new URLSearchParams("d=indoor&r=S&s=1&sv=0&n=w")).setup?.net).toBe("women");
  expect(parseSimulatorQuery(new URLSearchParams("d=indoor&r=S&s=1&sv=0&n=m")).setup?.net).toBe("men");
  expect(parseSimulatorQuery(new URLSearchParams("d=indoor&r=S&s=1&sv=0")).setup?.net).toBeNull();
  expect(parseSimulatorQuery(new URLSearchParams("d=indoor&r=S&s=1&sv=0&n=x")).setup?.net).toBeNull();
  expect(simulatorHash({ setup: { ...SETUPS[0]!, net: "women" }, commands: [] })).toContain("n=w");
  expect(simulatorHash({ setup: { ...SETUPS[0]!, net: null }, commands: [] })).not.toContain("n=");
});

it("encodes a decision compactly and decodes it exactly", () => {
  expect(CHOICES_CODEC.encode({ winner: "us", attackOutcome: "kill" })).toBe("u....k");
  expect(CHOICES_CODEC.encode({ winner: "them", setChoice: "opposite", attackOutcome: "dug" })).toBe("t...p.d");
  expect(CHOICES_CODEC.encode({ winner: "us", serveTechnique: "serve-topspin", receptionQuality: "perfect", setChoice: "outside", attackOutcome: "blocked" })).toBe("u.t.p.o.b");
  expect(CHOICES_CODEC.decode("u.t.p.o.b")).toEqual({ winner: "us", serveTechnique: "serve-topspin", receptionQuality: "perfect", setChoice: "outside", attackOutcome: "blocked" });
  for (const choices of COMMANDS) expect(CHOICES_CODEC.decode(CHOICES_CODEC.encode(choices))).toEqual(choices);
  expect(CHOICES_CODEC.decode("x.f.g.o.k")).toBeNull();
  expect(CHOICES_CODEC.decode("u.f.g.o")).toBeNull();
  expect(CHOICES_CODEC.decode("")).toBeNull();
});

it("treats malformed percent escapes as an unknown route without throwing", () => {
  for (const hash of ["#/%", "#/lessons/%E0%A4%A", "#/techniques/%ZZ"]) {
    const address = new URL(hash, "https://volleyball.example/");
    expect(address.hash).toBe(hash);
    expect(() => parseAddress(address.hash)).not.toThrow();
  }
  expect(parseAddress("#/%").route).toEqual({ page: "home" });
});


it("opens representable rule scenes with their authored serving side and leaves unsupported scenes unlinked", async () => {
  const { loadRulebook } = await import("../../🎯️targets/⚛️react/🔨️modules/🔌️library/📚️catalogs/🟦️.ts");
  const { sceneHash, lessonHash } = await import("../../🎯️targets/⚛️react/🔨️modules/🔌️library/🔗️deeplinks/🟦️.ts");
  for (const [discipline, id, serving, rotation, role] of [["indoor", "serving-team-free", "1", "1", "S"], ["indoor", "overlap", "0", "3", "S"], ["indoor", "service-order", "1", "1", "S"], ["beach", "service-order", "1", "1", "P1"], ["beach", "two-players", "0", "1", "P1"]] as const) {
    const book = await loadRulebook(discipline);
    const rule = book.sections.flatMap((section) => section.rules).find((candidate) => candidate.id === id)!;
    const hash = sceneHash(discipline, rule)!;
    const url = new URL(`https://volleyball.example${hash.slice(1)}`);
    expect([url.pathname, url.searchParams.get("d"), url.searchParams.get("sv"), url.searchParams.get("s"), url.searchParams.get("r")]).toEqual(["/simulator", discipline, serving, rotation, role]);
    expect(parseSimulatorQuery(url.searchParams).setup?.serving).toBe(serving === "1");
  }
  for (const [discipline, id] of [["indoor", "positional-fault"], ["indoor", "back-row-attack"], ["beach", "double-contact"]] as const) {
    const book = await loadRulebook(discipline);
    const rule = book.sections.flatMap((section) => section.rules).find((candidate) => candidate.id === id)!;
    expect(sceneHash(discipline, rule)).toBeNull();
  }
  for (const phase of ["serve", "receive"] as const) {
    const hash = lessonHash({ system: "beach-2", rotation: 2, phase, role: "P2" });
    expect(new URL(`https://volleyball.example${hash.slice(1)}`).searchParams.get("sv")).toBe(phase === "serve" ? "1" : "0");
  }
});
