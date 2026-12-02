/** 🏐️ Ball flight: equal to the scipy oracle on 22 seeded launches, closed-form and monotonicity invariants, impacts, net crossing, inverse problem, cancellation.
 * @see ./🐍️.py — the scipy oracle that writes `🧫️fixtures/🏐️ball-flight/🔣️.json`
 * @see ./🥒️.feature — the language-agnostic specification */
// #region 🔌️Adapters
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
// #endregion 🔌️Adapters
import { describe, expect, it } from "vitest";
import { BALLS, BALL_SPECS, accelerationOf, ballModel, createBall, createWake, dragCoefficient, magnusDirection, mechanicalEnergy, sampleBall, simulate, simulateBatch, solveLaunch, type BallModel, type FlightEnvironment, type Wake } from "../../🔨️modules/🏐️ball/🟦️.ts";
import { add, cross, dot, norm, normalize, seededRandom, solveLinear, sub, vec, type Vec3 } from "../../🔨️modules/📐️units/🟦️.ts";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = JSON.parse(readFileSync(resolve(here, "../../🧫️fixtures/🏐️ball-flight/🔣️.json"), "utf8")) as {
  models: Record<string, BallModel>;
  cases: { id: string; kind: string; ball: string; position: number[]; velocity: number[]; angularVelocity: number[]; wind: number[]; airDensity: number; wake: Omit<Wake, "seed">; times: number[]; expected: { position: number[][]; velocity: number[][]; angularVelocity: number[][] } }[];
};
const v3 = (a: number[]): Vec3 => vec(a[0]!, a[1]!, a[2]!);
const indoor = BALLS["fivb-indoor"]!;
const beach = BALLS["fivb-beach"]!;
const env = (ball: BallModel = indoor, extra: Partial<FlightEnvironment> = {}): FlightEnvironment => ({ ball, ...extra });
const still = (ball: BallModel): BallModel => ({ ...ball, floatAmplitude: 0 });
const launch = (speed: number, elevationDeg: number): Vec3 => vec(speed * Math.cos((elevationDeg * Math.PI) / 180), speed * Math.sin((elevationDeg * Math.PI) / 180), 0);

describe("units", () => {
  it("solves linear systems, crosses vectors and repeats seeds", () => {
    expect(solveLinear([[2, 1], [1, 3]], [3, 5])!.map(x => Math.round(x * 1e9) / 1e9)).toEqual([0.8, 1.4]);
    expect(solveLinear([[1, 2], [2, 4]], [1, 2])).toBeUndefined();
    expect(cross(vec(0, 0, 1), vec(1, 0, 0))).toEqual(vec(0, 1, 0));
    const a = seededRandom(7), b = seededRandom(7);
    expect([a(), a(), a()]).toEqual([b(), b(), b()]);
    expect(createWake(3)).toEqual(createWake(3));
    expect(createWake(3)).not.toEqual(createWake(4));
  });
});

describe("catalog", () => {
  it("holds the FIVB ranges with a source on every number", () => {
    const i = BALL_SPECS["fivb-indoor"]!, b = BALL_SPECS["fivb-beach"]!;
    expect([i.mass.min, i.mass.nominal, i.mass.max]).toEqual([0.26, 0.27, 0.28]);
    expect([i.circumference.min, i.circumference.max]).toEqual([0.65, 0.67]);
    expect([i.pressure.min, i.pressure.max]).toEqual([0.3, 0.325]);
    expect([b.circumference.min, b.circumference.max]).toEqual([0.66, 0.68]);
    expect([b.pressure.min, b.pressure.max]).toEqual([0.175, 0.225]);
    const walk = (o: unknown): void => {
      if (o && typeof o === "object") {
        if ("value" in o || "nominal" in o) expect((o as unknown as { source: string }).source.length).toBeGreaterThan(5);
        Object.values(o).forEach(walk);
      }
    };
    walk(i.aerodynamics); walk(b.surfaces); walk(i.mass);
  });
  it("matches the model the oracle integrated", () => {
    for (const [id, model] of Object.entries(fixture.models)) expect(ballModel(BALL_SPECS[id]!)).toEqual(model);
  });
  it("has the drag crisis between Re 2.5e5 and 3.5e5", () => {
    expect(dragCoefficient(1e5, indoor)).toBeCloseTo(0.47, 12);
    expect(dragCoefficient(2.5e5, indoor)).toBeCloseTo(0.47, 12);
    expect(dragCoefficient(3.5e5, indoor)).toBeCloseTo(0.2, 12);
    expect(dragCoefficient(8e5, indoor)).toBeCloseTo(0.2, 12);
    let last = 1;
    for (let re = 1e5; re < 6e5; re *= 1.02) {
      const cd = dragCoefficient(re, indoor);
      expect(cd).toBeLessThanOrEqual(last + 1e-15);
      last = cd;
    }
  });
});

describe("scipy oracle", () => {
  it("covers every serve, set, spike, sky-ball and wind case", () => {
    expect(fixture.cases.length).toBeGreaterThanOrEqual(20);
    expect(new Set(fixture.cases.map(c => c.kind))).toEqual(new Set(["float-serve", "topspin-serve", "jump-serve", "high-set", "spike", "sky-ball", "beach-wind"]));
  });
  for (const c of fixture.cases) {
    it(`${c.id} equals solve_ivp`, () => {
      const start = createBall(v3(c.position), v3(c.velocity), v3(c.angularVelocity), { seed: 0, ...c.wake });
      const e = env(BALLS[c.ball]!, { airDensity: c.airDensity, wind: v3(c.wind) });
      const t = simulate(start, e, { duration: c.times[c.times.length - 1]! });
      c.times.forEach((time, i) => {
        const s = sampleBall(t, time);
        expect(norm(sub(s.position, v3(c.expected.position[i]!)))).toBeLessThan(1e-6);
        expect(norm(sub(s.velocity, v3(c.expected.velocity[i]!)))).toBeLessThan(1e-4);
        expect(norm(sub(s.angularVelocity, v3(c.expected.angularVelocity[i]!)))).toBeLessThan(1e-4);
      });
    });
  }
});

describe("invariants", () => {
  it("without air is the closed-form parabola", () => {
    const p0 = vec(-9, 3, 1), v0 = vec(18, 6, 2);
    const e = env(indoor, { airDensity: 0 });
    const t = simulate(createBall(p0, v0, vec(0, 0, -80)), e, { duration: 1.3 });
    for (const time of [0.2, 0.7, 1.3]) {
      const s = sampleBall(t, time);
      const expected = vec(p0.x + v0.x * time, p0.y + v0.y * time - 0.5 * 9.80665 * time * time, p0.z + v0.z * time);
      expect(norm(sub(s.position, expected))).toBeLessThan(1e-9);
    }
  });
  it("loses energy to drag only, whatever the spin and wake", () => {
    const e = env(indoor, { wind: vec(-3, 0, 2) });
    const t = simulate(createBall(vec(-9, 3, 0), launch(24, 6), vec(15, 4, -90), createWake(5)), e, { duration: 1.5 });
    let last = Infinity;
    for (const s of t.samples) {
      const energy = mechanicalEnergy(s, { ball: indoor });
      if (e.wind) continue;
      expect(energy).toBeLessThanOrEqual(last + 1e-9);
      last = energy;
    }
    const calm = simulate(createBall(vec(-9, 3, 0), launch(24, 6), vec(15, 4, -90), createWake(5)), env(indoor), { duration: 1.5 });
    let prev = Infinity;
    for (const s of calm.samples) {
      const energy = mechanicalEnergy(s, env(indoor));
      expect(energy).toBeLessThanOrEqual(prev + 1e-9);
      prev = energy;
    }
    expect(prev).toBeLessThan(mechanicalEnergy(calm.samples[0]!, env(indoor)));
  });
  it("lets topspin dive earlier than a spinless ball and backspin carry further", () => {
    const land = (spin: Vec3): number => simulate(createBall(vec(-9, 3, 0), launch(22, 6), spin), env(still(indoor)), { duration: 3, surface: "floor" }).events.find(x => x.kind === "bounce")!.position.x;
    const top = land(vec(0, 0, -100)), none = land(vec(0, 0, 0)), back = land(vec(0, 0, 100));
    expect(top).toBeLessThan(none - 0.5);
    expect(back).toBeGreaterThan(none + 0.3);
  });
  it("points the Magnus force along ω × v", () => {
    const m = still(indoor);
    const v = vec(20, 2, 1), w = vec(25, 40, -60);
    const a1 = accelerationOf(createBall(vec(0, 3, 0), v, w), env(m)).linear;
    const a0 = accelerationOf(createBall(vec(0, 3, 0), v, vec(0, 0, 0)), env(m)).linear;
    const direction = normalize(sub(a1, a0));
    expect(dot(direction, magnusDirection(w, v))).toBeGreaterThan(0.99);
    expect(dot(direction, normalize(cross(w, v)))).toBeGreaterThan(0.99);
    expect(accelerationOf(createBall(vec(0, 3, 0), vec(20, 0, 0), vec(0, 0, -100)), env(m)).linear.y).toBeLessThan(accelerationOf(createBall(vec(0, 3, 0), vec(20, 0, 0), vec(0, 0, 0)), env(m)).linear.y);
  });
  it("decays spin slowly", () => {
    const t = simulate(createBall(vec(-9, 3, 0), launch(20, 10), vec(0, 0, -100)), env(), { duration: 1 });
    const w = norm(t.samples[t.samples.length - 1]!.angularVelocity);
    expect(w).toBeLessThan(100);
    expect(w).toBeGreaterThan(95);
  });
  it("repeats a seeded float bit for bit and drifts with the seed", () => {
    const run = (seed: number): Vec3 => simulate(createBall(vec(-9, 3, 0), launch(18, 4), vec(0, 0, 0), createWake(seed)), env(), { duration: 0.55 }).samples.at(-1)!.position;
    expect(run(11)).toEqual(run(11));
    const base = simulate(createBall(vec(-9, 3, 0), launch(18, 4)), env(still(indoor)), { duration: 0.55 }).samples.at(-1)!.position;
    const drifts = Array.from({ length: 24 }, (_, s) => norm(sub(run(s), base)));
    expect(Math.max(...drifts)).toBeGreaterThan(0.08);
    expect(Math.max(...drifts)).toBeLessThan(1);
    expect(new Set(drifts.map(d => d.toFixed(6))).size).toBeGreaterThan(20);
  });
  it("suppresses the float of a spinning ball", () => {
    const run = (seed: number): Vec3 => simulate(createBall(vec(-9, 3, 0), launch(18, 4), vec(0, 0, -120), createWake(seed)), env(), { duration: 0.55 }).samples.at(-1)!.position;
    const spread = Math.max(...Array.from({ length: 12 }, (_, s) => norm(sub(run(s), run(0)))));
    expect(spread).toBeLessThan(0.02);
  });
  it("converges with the RK4 order", () => {
    const start = createBall(vec(-9, 3, 0), launch(22, 8), vec(10, 5, -90), createWake(2));
    const end = (dt: number): Vec3 => simulate(start, env(), { duration: 1, dt }).samples.at(-1)!.position;
    const ref = end(0.0005);
    const e1 = norm(sub(end(0.02), ref)), e2 = norm(sub(end(0.01), ref));
    expect(e1 / e2).toBeGreaterThan(8);
    expect(norm(sub(end(0.002), ref))).toBeLessThan(1e-6);
  });
  it("samples between steps by Hermite interpolation", () => {
    const t = simulate(createBall(vec(-9, 3, 0), launch(22, 8), vec(0, 0, -90)), env(), { duration: 1 });
    const fine = simulate(createBall(vec(-9, 3, 0), launch(22, 8), vec(0, 0, -90)), env(), { duration: 1, dt: 0.0001 });
    for (const time of [0.1013, 0.5557, 0.9991]) expect(norm(sub(sampleBall(t, time).position, sampleBall(fine, time).position))).toBeLessThan(1e-6);
  });
});

describe("impact", () => {
  it("rebounds a vertical drop with the restitution speed", () => {
    const e = env(indoor, { airDensity: 0 });
    const t = simulate(createBall(vec(0, indoor.radiusM + 2, 0), vec(0, 0, 0)), e, { duration: 2, surface: "floor" });
    const bounce = t.events.find(x => x.kind === "bounce")!;
    const speed = Math.sqrt(2 * 9.80665 * 2);
    expect(bounce.kind === "bounce" && bounce.speed).toBeCloseTo(speed, 5);
    expect(t.samples.at(-1)!.velocity.y).toBeCloseTo(indoor.floor.restitution * speed, 5);
  });
  it("brings a sliding ball to rolling and lets it gain topspin", () => {
    const e = env(indoor, { airDensity: 0 });
    const t = simulate(createBall(vec(0, indoor.radiusM + 0.5, 0), vec(5, 0, 0)), e, { duration: 1, surface: "floor" });
    const s = t.samples.at(-1)!;
    expect(s.angularVelocity.z).toBeLessThan(0);
    expect(s.velocity.x + indoor.radiusM * s.angularVelocity.z).toBeCloseTo(0, 6);
    expect(s.velocity.x).toBeLessThan(5);
  });
  it("rebounds less on sand and sinks into it", () => {
    const run = (surface: "floor" | "sand"): { z: number; vz: number } => {
      const t = simulate(createBall(vec(0, 2, 0), vec(3, -4, 0)), env(beach, { airDensity: 0 }), { duration: 2, surface });
      const b = t.events.find(x => x.kind === "bounce")!;
      return { z: b.position.y, vz: t.samples.at(-1)!.velocity.y };
    };
    expect(run("sand").vz).toBeLessThan(run("floor").vz);
    expect(run("sand").z).toBeCloseTo(beach.radiusM - beach.sand.sink, 6);
    expect(run("floor").z).toBeCloseTo(beach.radiusM, 6);
  });
  it("comes to rest after small bounces", () => {
    const t = simulate(createBall(vec(0, 0.5, 0), vec(0, 0, 0)), env(indoor, { airDensity: 0 }), { duration: 10, surface: "floor", maxBounces: 99 });
    expect(t.end).toBe("rest");
    expect(t.events.filter(x => x.kind === "bounce").length).toBeGreaterThan(3);
  });
});

describe("net", () => {
  const net = { netHeightM: 2.43, halfWidthM: 4.5, netX: 0 };
  const cross_ = (x: number, z: number, mode?: "deflect" | "stop" | "pass") => {
    const t = 0.5;
    const z0 = z + 0.5 * 9.80665 * t * t;
    const run = simulate(createBall(vec(-5, z0, x), vec(10, 0, 0)), env(indoor, { airDensity: 0 }), { duration: 1.5, net, surface: "floor", netContact: mode });
    return { run, event: run.events.find(e => e.kind === "net")! };
  };
  it("reports over, net, antenna and outside with the clearance", () => {
    const over = cross_(0, 3);
    expect(over.event.kind === "net" && over.event.result).toBe("over");
    expect(over.event.kind === "net" && over.event.clearanceM).toBeCloseTo(3 - indoor.radiusM - 2.43, 3);
    expect(cross_(0, 2.2).event).toMatchObject({ result: "net" });
    expect(cross_(4.45, 3).event).toMatchObject({ result: "antenna" });
    expect(cross_(5.2, 3).event).toMatchObject({ result: "outside" });
  });
  it("deflects, stops or passes a ball that hits the tape", () => {
    expect(cross_(0, 2.2).run.samples.at(-1)!.position.x).toBeLessThan(0);
    expect(cross_(0, 2.2, "stop").run.end).toBe("net");
    expect(cross_(0, 2.2, "pass").run.events.some(e => e.kind === "net")).toBe(false);
  });
});

describe("solveLaunch", () => {
  const check = (name: string, from: Vec3, to: Vec3, spin: Vec3, extra: { flightTime?: number; apexHeight?: number }, e: FlightEnvironment, wake = createWake(3)): void =>
    it(name, () => {
      const s = solveLaunch({ from, to, spin, env: e, wake, ...extra });
      expect(s.converged).toBe(true);
      expect(s.errorM).toBeLessThan(0.01);
      const run = simulate(createBall(from, s.velocity, spin, wake), e, { duration: s.flightTime });
      expect(norm(sub(run.samples.at(-1)!.position, to))).toBeLessThan(0.01);
      if (extra.apexHeight !== undefined) {
        expect(Math.abs(s.apexHeight - extra.apexHeight)).toBeLessThan(0.01);
        expect(Math.max(...run.samples.map(x => x.position.y))).toBeCloseTo(extra.apexHeight, 1);
      }
      if (extra.flightTime !== undefined) expect(s.flightTime).toBe(extra.flightTime);
    });
  check("float serve by flight time", vec(-9, 3, 0), vec(6, 1, 2), vec(0, 0, 0), { flightTime: 0.9 }, env());
  check("topspin serve by flight time", vec(-9, 3.2, -1), vec(5, 0.3, -3), vec(0, 0, -110), { flightTime: 0.62 }, env());
  check("jump serve into the deep corner", vec(-10, 3.4, 3), vec(8, 0.2, -4), vec(12, 0, -150), { flightTime: 0.55 }, env());
  check("high set by apex height", vec(-2, 1.1, 4), vec(0.5, 3.2, 3.5), vec(0, 0, 5), { apexHeight: 5.2 }, env());
  check("high pass by apex height", vec(-6, 0.6, 0), vec(-2, 2.5, -1), vec(8, 0, 0), { apexHeight: 5.5 }, env());
  check("spike by flight time", vec(-2.5, 3.3, -3), vec(6, 0.2, 2), vec(0, 0, -70), { flightTime: 0.38 }, env());
  check("sky-ball by apex height", vec(-9, 2, 0), vec(8, 0.2, 1), vec(0, 0, 0), { apexHeight: 14 }, env());
  check("beach serve in wind", vec(-8, 2.8, 2), vec(6, 0.2, -2), vec(0, 0, -40), { flightTime: 1.0 }, env(beach, { wind: vec(-3, 0, 4) }));
  it("rejects an apex below an end", () => {
    expect(() => solveLaunch({ from: vec(0, 3, 0), to: vec(5, 1, 0), spin: vec(0, 0, 0), env: env(), apexHeight: 2.5 })).toThrow(RangeError);
  });
});

describe("cancellation", () => {
  it("rejects an aborted batch with the abort reason", async () => {
    const jobs = Array.from({ length: 400 }, (_, i) => ({ start: createBall(vec(-9, 3, 0), launch(20, 5), vec(0, 0, 0), createWake(i)), env: env(), options: { duration: 3, surface: "floor" as const } }));
    const control = new AbortController();
    let done = 0;
    await expect(simulateBatch(jobs, { signal: control.signal, progress: d => { done = d; if (d === 5) control.abort(new Error("stop")); } })).rejects.toThrow("stop");
    expect(done).toBe(5);
  });
  it("completes an unaborted batch and reports progress", async () => {
    const jobs = Array.from({ length: 6 }, (_, i) => ({ start: createBall(vec(-9, 3, 0), launch(20, 5), vec(0, 0, 0), createWake(i)), env: env(), options: { duration: 1 } }));
    const seen: number[] = [];
    const out = await simulateBatch(jobs, { progress: d => seen.push(d) });
    expect(out.length).toBe(6);
    expect(seen).toEqual([1, 2, 3, 4, 5, 6]);
  });
  it("aborts a single simulation", () => {
    const c = new AbortController();
    c.abort();
    expect(() => simulate(createBall(vec(0, 3, 0), vec(10, 0, 0)), env(), { duration: 5, signal: c.signal })).toThrow();
  });
});

void add;
