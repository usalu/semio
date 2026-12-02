/** 🔄️ Rotation: side-out cycle, line-ups with the libero swap, FIVB 2025-2028 overlap legality of every receive formation, the free serving team, seeded position sets equal to the shapely oracle, player views, beach side switches, and the ajv schema validation of the court and system catalogs.
 * Oracle: `🐍️.py` (independent ring simulation and shapely half-plane geometry) writes `🧫️fixtures/🔄️rotation/🔣️.json`; ajv validates the catalogs (test only).
 * @see ./🥒️.feature — the language-agnostic specification
 * @see ../../🧫️fixtures/🔄️rotation/🔣️.json — the vectors */
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import Ajv from "ajv";
import addFormats from "ajv-formats";
import { describe, expect, it } from "vitest";
import {
  BEACH_PAIR, FIVE_ONE, FRONT_ZONES, ROTATION_CYCLE, ZONES, courtLineup, courtViolations, formation, lineup, nextRotation, overlapViolations, playerView, rotate, serveViolations, serverOf, sideSwitchDue, violationKey,
  type Phase, type Positions, type Rotation, type RoleId,
} from "../../🔨️modules/🔄️rotation/🟦️.ts";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const read = (...parts: string[]) => JSON.parse(readFileSync(resolve(root, ...parts), "utf8"));
type Vector = { id: string; rotation: Rotation; serve: boolean; positions: Record<string, { x: number; z: number }>; expected: string[] };
type Foot = { x: number; z: number };
const fixture = read("🧫️fixtures", "🔄️rotation", "🔣️.json") as {
  marginM: number;
  sideOut: Record<string, number>;
  lineups: Record<string, Record<string, string>>;
  courtLineups: Record<string, { receive: Record<string, string>; serve: Record<string, string> }>;
  cycle: string[];
  formations: Record<string, Record<Phase, Record<string, Foot>>>;
  random: Vector[];
  legalShare: number;
};
const PHASES: Phase[] = ["receive", "serve", "base-defense", "attack", "transition"];
const rotations = ROTATION_CYCLE.slice().sort() as Rotation[];

describe("side-out rotation", () => {
  it("moves the setter zone as the oracle ring simulation", () => {
    for (const k of rotations) expect(rotate(k)).toBe(fixture.sideOut[String(k)]);
  });
  it("visits S1, S6, S5, S4, S3, S2 and returns to the start after six side-outs", () => {
    const seen: string[] = [];
    let r: Rotation = 1;
    for (let i = 0; i < 6; i++) {
      seen.push(`S${r}`);
      r = rotate(r);
    }
    expect(seen).toEqual(fixture.cycle);
    expect(r).toBe(1);
  });
  it("moves every player one zone clockwise (2 to 1, 1 to 6, 6 to 5, 5 to 4, 4 to 3, 3 to 2)", () => {
    for (const k of rotations) {
      const before = lineup(FIVE_ONE, k);
      const after = lineup(FIVE_ONE, rotate(k));
      for (const z of ZONES) expect(after[((z - 1) || 6) as typeof z]).toBe(before[z]);
    }
  });
  it("gives every player every zone exactly once in a full cycle", () => {
    for (const role of FIVE_ONE.zoneOrder!) expect(new Set(ROTATION_CYCLE.map((k) => ZONES.find((z) => lineup(FIVE_ONE, k)[z] === role))).size).toBe(6);
  });
  it("keeps the setter opposite the opposite, the outside hitters and the middle blockers three zones apart", () => {
    for (const k of rotations) {
      const l = lineup(FIVE_ONE, k);
      const zone = (role: RoleId) => ZONES.find((z) => l[z] === role)!;
      for (const [a, b] of [["S", "OPP"], ["OH1", "OH2"], ["MB1", "MB2"]] as const) expect(Math.abs(zone(a) - zone(b))).toBe(3);
    }
  });
  it("alternates the beach server", () => {
    expect(nextRotation(BEACH_PAIR, 1)).toBe(2);
    expect(nextRotation(BEACH_PAIR, 2)).toBe(1);
  });
});

describe("line-ups and the libero", () => {
  it("equals the oracle line-ups and the libero line-ups", () => {
    for (const k of rotations) {
      expect(Object.fromEntries(Object.entries(lineup(FIVE_ONE, k)).map(([z, r]) => [z, r]))).toEqual(fixture.lineups[`S${k}`]);
      expect(courtLineup(FIVE_ONE, k, "receive")).toEqual(Object.fromEntries(Object.entries(fixture.courtLineups[`S${k}`]!.receive)));
      expect(courtLineup(FIVE_ONE, k, "serve")).toEqual(Object.fromEntries(Object.entries(fixture.courtLineups[`S${k}`]!.serve)));
    }
  });
  it("never puts the libero in the front row and replaces exactly the back-row middle blocker", () => {
    for (const k of rotations)
      for (const phase of PHASES) {
        const court = courtLineup(FIVE_ONE, k, phase);
        for (const z of FRONT_ZONES) expect(court[z]).not.toBe("L");
        const middles = ZONES.filter((z) => court[z].startsWith("MB"));
        expect(middles.every((z) => FRONT_ZONES.includes(z) || (phase === "serve" && z === 1))).toBe(true);
        expect(Object.values(court).filter((r) => r === "L").length).toBe(phase === "serve" && lineup(FIVE_ONE, k)[1].startsWith("MB") ? 0 : 1);
      }
  });
  it("brings the middle blocker back when the rotation moves him from zone 5 to zone 4", () => {
    const k = 3 as Rotation;
    expect(courtLineup(FIVE_ONE, k, "receive")[5]).toBe("L");
    const after = rotate(k);
    expect(lineup(FIVE_ONE, after)[4]).toBe("MB1");
    expect(courtLineup(FIVE_ONE, after, "receive")[4]).toBe("MB1");
    expect(Object.values(courtLineup(FIVE_ONE, after, "receive"))).toContain("L");
  });
  it("lets the middle blocker in zone 1 serve without the libero", () => {
    for (const k of rotations) {
      const base = lineup(FIVE_ONE, k);
      const serving = courtLineup(FIVE_ONE, k, "serve");
      expect(serving[1]).toBe(base[1]);
      if (base[1].startsWith("MB")) expect(Object.values(serving)).not.toContain("L");
      else expect(Object.values(serving)).toContain("L");
    }
  });
});

describe("overlap rule 7.4 (receiving team) and the free serving team", () => {
  it("accepts every receive formation of the catalog with a margin of 0.1 m", () => {
    for (const k of rotations) {
      const rot = FIVE_ONE.rotations.find((r) => r.id === k)!;
      expect(overlapViolations(rot.receive as Record<string, Foot>, k, { margin: fixture.marginM }), `S${k} receive`).toEqual([]);
    }
  });
  it("leaves the serving team free: only the court boundary applies and the server stands in zone 1", () => {
    let broken = 0;
    for (const k of rotations) {
      const rot = FIVE_ONE.rotations.find((r) => r.id === k)!;
      expect(serveViolations(FIVE_ONE, rot.serve as Record<string, Foot>, k), `S${k} serve`).toEqual([]);
      expect(rot.serve[serverOf(FIVE_ONE, k)]!.x).toBeLessThan(-9);
      if (overlapViolations(rot.serve as Record<string, Foot>, k, { margin: 0 }).length > 0) broken++;
    }
    expect(broken).toBeGreaterThanOrEqual(3);
  });
  it("pre-positions the serving team in base defence with the back-row setter already releasing", () => {
    for (const k of rotations) {
      const serve = formation(FIVE_ONE, k, "serve");
      const defence = formation(FIVE_ONE, k, "base-defense");
      for (const [role, p] of Object.entries(serve) as [RoleId, { x: number; z: number }][]) {
        if (role === serverOf(FIVE_ONE, k) || role === "S") continue;
        expect(p, `S${k} ${role}`).toEqual(defence[role]);
      }
      const setter = serve.S!;
      if (serverOf(FIVE_ONE, k) !== "S") expect(setter.x).toBeGreaterThanOrEqual(-3.5);
    }
  });
  it("covers every role on the court in the explicit formations and explains each", () => {
    for (const k of rotations) {
      const rot = FIVE_ONE.rotations.find((r) => r.id === k)!;
      expect(Object.keys(rot.receive).sort()).toEqual(Object.values(courtLineup(FIVE_ONE, k, "receive")).sort());
      expect(Object.keys(rot.serve).sort()).toEqual(Object.values(courtLineup(FIVE_ONE, k, "serve")).sort());
      for (const phase of ["receive", "serve"] as const) for (const role of Object.keys(rot[phase]) as RoleId[]) expect(rot.why[phase][role]!.en.length).toBeGreaterThan(20);
    }
  });
  it("reports a front-row player behind a back-row player", () => {
    const rot = FIVE_ONE.rotations.find((r) => r.id === 1)!;
    const bad = { ...(rot.receive as Record<string, Foot>), OH1: { x: -5, z: 2.6 } };
    expect(overlapViolations(bad, 1).map(violationKey)).toContain("front-back:OH1:S");
  });
  it("reports players in the wrong lateral order and players outside the court", () => {
    const rot = FIVE_ONE.rotations.find((r) => r.id === 1)!;
    const bad = { ...(rot.receive as Record<string, Foot>), MB1: { x: -1.4, z: 3.5 }, OPP: { x: -1.2, z: -4.9 } };
    const keys = overlapViolations(bad, 1).map(violationKey);
    expect(keys).toContain("left-right:MB1:OH1");
    expect(keys).toContain("out-of-court:OPP");
  });
  it("treats an equal distance as a violation and exempts the server of the serving team", () => {
    const rot = FIVE_ONE.rotations.find((r) => r.id === 1)!;
    const tie = { ...(rot.receive as Record<string, Foot>), S: { x: -3.2, z: 4.2 } };
    expect(overlapViolations(tie, 1).map(violationKey)).toContain("front-back:OH1:S");
    const serve = rot.serve as Record<string, Foot>;
    expect(serveViolations(FIVE_ONE, { ...serve, S: { x: -12, z: 0 } }, 1)).toEqual([]);
    expect(serveViolations(FIVE_ONE, { ...serve, OH1: { x: 0.5, z: 0 } }, 1).map(violationKey)).toEqual(["out-of-court:OH1"]);
  });
  it("equals the shapely oracle on every seeded position set", () => {
    expect(fixture.random.length).toBeGreaterThanOrEqual(600);
    expect(fixture.legalShare).toBeGreaterThan(0.05);
    expect(fixture.legalShare).toBeLessThan(0.95);
    for (const v of fixture.random) {
      const found = (v.serve ? serveViolations(FIVE_ONE, v.positions, v.rotation) : overlapViolations(v.positions, v.rotation, { margin: fixture.marginM })).map(violationKey);
      expect(found, v.id).toEqual(v.expected);
    }
  });
});

describe("formations", () => {
  it("equals the oracle formations of every phase and rotation", () => {
    for (const k of rotations)
      for (const phase of PHASES) {
        const got = formation(FIVE_ONE, k, phase);
        const expected = fixture.formations[`S${k}`]![phase];
        expect(Object.keys(got).sort(), `S${k} ${phase}`).toEqual(Object.keys(expected).sort());
        for (const [role, p] of Object.entries(expected)) expect(got[role as RoleId]).toEqual({ x: p.x, y: 0, z: p.z });
      }
  });
  it("keeps every formation inside our half and the setter on the right side at his target", () => {
    for (const k of rotations)
      for (const phase of PHASES) {
        const got = formation(FIVE_ONE, k, phase);
        const outside = serveViolations(FIVE_ONE, got, k);
        expect(outside, `S${k} ${phase}`).toEqual([]);
      }
    for (const k of rotations) {
      const p = formation(FIVE_ONE, k, "attack").S!;
      expect(p.z).toBeGreaterThan(0.5);
      expect(p.z).toBeLessThan(2.5);
      expect(p.x).toBeGreaterThanOrEqual(-1);
      expect(p.x).toBeLessThanOrEqual(-0.5);
    }
  });
  it("sends the outside hitter to zone 4, the middle blocker to zone 3 and the opposite to zone 2 in the front row", () => {
    for (const k of rotations) {
      const attack = formation(FIVE_ONE, k, "attack");
      const court = courtLineup(FIVE_ONE, k, "attack");
      for (const z of FRONT_ZONES) {
        const p = attack[court[z]]!;
        if (court[z].startsWith("OH")) expect(p.z).toBeLessThan(-3);
        if (court[z].startsWith("MB")) expect(Math.abs(p.z)).toBeLessThan(1.5);
        if (court[z] === "OPP") expect(p.z).toBeGreaterThan(3);
      }
    }
  });
});

describe("player views", () => {
  it("answers where to start and where to go next for every role of every rotation", () => {
    for (const k of rotations)
      for (const phase of PHASES)
        for (const role of FIVE_ONE.roles.map((r) => r.id)) {
          const view = playerView(FIVE_ONE, role, { rotation: k, phase });
          const here = formation(FIVE_ONE, k, phase)[role];
          expect(view.onCourt).toBe(here !== undefined);
          expect(view.explanation.en.length).toBeGreaterThan(10);
          expect(view.explanation.de.length).toBeGreaterThan(10);
          if (here) {
            expect(view.start).toEqual(here);
            expect(view.path[0]!.phase).toBe(phase);
            expect(view.path.at(-1)!.phase).toBe(view.next);
          } else expect(view.path).toEqual([]);
        }
  });
  it("sends the receiving setter in S1 from zone 1 to the target via the transition", () => {
    const view = playerView(FIVE_ONE, "S", { rotation: 1, phase: "receive" });
    expect(view.zone).toBe(1);
    expect(view.next).toBe("attack");
    expect(view.path.map((p) => p.phase)).toEqual(["receive", "transition", "attack"]);
    expect(view.target).toEqual({ x: -0.7, y: 0, z: 1.5 });
    expect(view.afterSideOut?.rotation).toBe(6);
  });
  it("tells the swapped-out middle blocker and the benched libero apart", () => {
    const mb = playerView(FIVE_ONE, "MB2", { rotation: 1, phase: "receive" });
    expect(mb.onCourt).toBe(false);
    expect(mb.substitute).toBe("L");
    const libero = playerView(FIVE_ONE, "L", { rotation: 2, phase: "receive" });
    expect(libero.onCourt).toBe(true);
    const front = playerView(FIVE_ONE, "L", { rotation: 4, phase: "receive" });
    expect(front.onCourt).toBe(true);
  });
});

describe("beach pair", () => {
  it("splits the court on receive and keeps every position in the court", () => {
    for (const r of [1, 2] as Rotation[])
      for (const phase of PHASES) {
        const f = formation(BEACH_PAIR, r, phase, { serving: r === 1 });
        expect(Object.keys(f).sort()).toEqual(["P1", "P2"]);
        expect(courtViolations(f, undefined, phase === "serve" ? (`P${r}` as RoleId) : undefined)).toEqual([]);
      }
    const receive = formation(BEACH_PAIR, 1, "receive");
    expect(receive.P1!.z).toBeLessThan(0);
    expect(receive.P2!.z).toBeGreaterThan(0);
  });
  it("makes the non-server block at the net and the server defend", () => {
    const f = formation(BEACH_PAIR, 1, "base-defense");
    expect(f.P2!.x).toBeGreaterThan(-1.5);
    expect(f.P1!.x).toBeLessThan(-4);
    expect(playerView(BEACH_PAIR, "P2", { rotation: 1, phase: "serve" }).next).toBe("base-defense");
  });
  it("switches sides every 7 points in sets 1 and 2 and every 5 points in set 3", () => {
    const due = (set: number) => Array.from({ length: 22 }, (_, p) => p).filter((p) => sideSwitchDue(BEACH_PAIR, p, set));
    expect(due(1)).toEqual([7, 14, 21]);
    expect(due(2)).toEqual([7, 14, 21]);
    expect(due(3)).toEqual([5, 10, 15, 20]);
  });
  it("lists four hand signals", () => {
    expect(BEACH_PAIR.signals!.map((s) => s.id)).toEqual(["line", "angle", "no-block", "read"]);
  });
});

describe("schema validation of the catalog", () => {
  const ajv = new Ajv({ allErrors: true, strict: false });
  addFormats(ajv);
  const compiled = (schemaPath: string[]) => {
    const schema = read(...schemaPath);
    return ajv.getSchema(schema.$id) ?? ajv.compile(schema);
  };
  const check = (schemaPath: string[], dataPath: string[]) => {
    const validate = compiled(schemaPath);
    const ok = validate(read(...dataPath));
    expect(validate.errors ?? []).toEqual([]);
    expect(ok).toBe(true);
  };
  it("validates the court catalog", () => check(["🧬️schema", "🏟️court", "🔣️.json"], ["🗂️catalog", "🏟️courts", "🔣️.json"]));
  it("validates the 5-1 system", () => check(["🧬️schema", "🔄️rotation", "🔣️.json"], ["🗂️catalog", "🔄️systems", "5-1", "🔣️.json"]));
  it("validates the beach system", () => check(["🧬️schema", "🔄️rotation", "🔣️.json"], ["🗂️catalog", "🔄️systems", "beach-2", "🔣️.json"]));
  it("rejects a formation with a point outside our half and an unknown role", () => {
    const validate = compiled(["🧬️schema", "🔄️rotation", "🔣️.json"]);
    const doc = read("🗂️catalog", "🔄️systems", "5-1", "🔣️.json");
    doc.system.rotations[0].receive.S.x = 3;
    expect(validate(doc)).toBe(false);
    const doc2 = read("🗂️catalog", "🔄️systems", "5-1", "🔣️.json");
    doc2.system.rotations[0].receive.Q = { x: -1, z: 0 };
    expect(validate(doc2)).toBe(false);
  });
  it("carries the court dimensions of the rules", () => {
    const courts = read("🗂️catalog", "🏟️courts", "🔣️.json").courts as { id: string; lengthM: number; widthM: number; net: { heightMenM: number; heightWomenM: number } }[];
    const indoor = courts.find((c) => c.id === "indoor")!;
    const beach = courts.find((c) => c.id === "beach")!;
    expect([indoor.lengthM, indoor.widthM, beach.lengthM, beach.widthM]).toEqual([18, 9, 16, 8]);
    expect([indoor.net.heightMenM, indoor.net.heightWomenM]).toEqual([2.43, 2.24]);
    expect([beach.net.heightMenM, beach.net.heightWomenM]).toEqual([2.43, 2.24]);
  });
});
