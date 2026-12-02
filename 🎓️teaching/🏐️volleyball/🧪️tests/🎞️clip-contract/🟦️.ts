/** 🎞️ Clip contract: the contract of the choreographer with the staffage player clips is derived from the assets, never typed in. The stored derivation equals a fresh one, validates against its schema, every technique of every discipline resolves a clip, the ball events obey the physics of the clips and the baked in-place travel of the figures equals the contract's travel.
 * Oracle: `🐍️.py` (independent re-derivation of the events from the raw asset JSON with the standard library, numpy checks of the paths). Set `VOLLEYBALL_WRITE_FIXTURES=1` to rewrite the derived contract.
 * @see ./🥒️.feature — the language-agnostic specification
 * @see ../../🔨️modules/🎬️rally/📋️clips/🧮️derive/🟦️.ts — the derivation */
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import Ajv from "ajv/dist/2020.js";
import { describe, expect, it } from "vitest";
import type { DerivedClips } from "../../🧬️schema/🎞️clips/🟦️.ts";
import { bakeClip, loadFigure } from "../../🔨️modules/🧍️figures/🟦️.ts";
import { loadStaffage } from "../../🔨️modules/🧍️figures/🔌️staffage/📥️files/🟦️.ts";
import { evaluate, evaluateDrawing } from "../../../🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { ALIASES, DERIVED, TECHNIQUES, contactAt, courtFor, mirrorable, playedBy, positionAt, travelAt } from "../../🔨️modules/🎬️rally/📋️clips/🟦️.ts";
import { deriveClips, type PlayerAsset } from "../../🔨️modules/🎬️rally/📋️clips/🧮️derive/🟦️.ts";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const read = (...p: string[]) => JSON.parse(readFileSync(resolve(root, ...p), "utf8"));
const humans = "../🏛️architecture/🧍️staffage/🗂️catalog/👤️humans";
const ASSETS = { indoor: "volleyball-player", beach: "beach-volleyball-player" } as const;
const derivedPath = resolve(root, "🗂️catalog/🎞️clips/🧮️derived/🔣️.json");
const fresh = (): DerivedClips => ({
  schema: "semio.volleyball.clips/v1",
  hz: DERIVED.hz,
  players: Object.fromEntries((["indoor", "beach"] as const).map((d) => [d, { asset: ASSETS[d], clips: deriveClips(read(humans, ASSETS[d], "🔣️.json").asset as PlayerAsset, DERIVED.hz) }])) as never,
});

if (process.env.VOLLEYBALL_WRITE_FIXTURES) writeFileSync(derivedPath, `${JSON.stringify(fresh())}\n`);

describe("derived contract", () => {
  it("equals a fresh derivation from the two player assets", () => {
    expect(JSON.parse(readFileSync(derivedPath, "utf8"))).toEqual(JSON.parse(JSON.stringify(fresh())));
  });
  it("validates against the schema", () => {
    const ajv = new Ajv({ allErrors: true, strict: false });
    const ok = ajv.validate(read("🧬️schema/🎞️clips/🔣️.json"), DERIVED);
    expect(ajv.errors ?? []).toEqual([]);
    expect(ok).toBe(true);
  });
  it("covers every clip of both assets with the duration of the asset", () => {
    for (const d of ["indoor", "beach"] as const) {
      const asset = read(humans, ASSETS[d], "🔣️.json").asset as PlayerAsset;
      expect(Object.keys(DERIVED.players[d].clips).sort()).toEqual(asset.clips.map((c) => c.id).sort());
      for (const c of asset.clips) expect(DERIVED.players[d].clips[c.id]!.durationS).toBe(c.durationS);
    }
  });
});

describe("techniques resolve clips", () => {
  it("every technique of every discipline it is played in has a clip of the player, by itself or by an authored alias", () => {
    for (const t of Object.values(TECHNIQUES)) for (const d of t.discipline) {
      const p = playedBy(t.id, d);
      expect(DERIVED.players[d].clips[p.id], `${t.id} ${d}`).toBeDefined();
      expect(p.contract.contactS, `${t.id} ${d} contact`).toBeDefined();
      expect(p.contract.contact!.heightM, `${t.id} ${d} height`).toBeGreaterThan(t.id === "dig-pancake" ? 0.105 : 0.2);
    }
  });
  it.each(["indoor", "beach"] as const)("drives both hands from behind the shoulders into the %s swing block", discipline => {
    const swing = playedBy("block-single-swing", discipline), readBlock = playedBy("block-single-read", discipline);
    expect(swing.id).toBe("swing-block-jump");
    expect(readBlock.id).toBe("block-jump");
    const asset = read(humans, ASSETS[discipline], "🔣️.json").asset;
    const takeoff = swing.contract.takeoffS!;
    const sample = (clip: string, t: number) => evaluate(asset, { kind: "clip", clip, timeS: t });
    const close = sample("swing-block-close", DERIVED.players[discipline].clips["swing-block-close"]!.durationS);
    const back = sample(swing.id, takeoff * 0.53), up = sample(swing.id, takeoff), readPose = sample(readBlock.id, takeoff * 0.53);
    for (const side of ["l", "r"]) {
      const offset = (pose: typeof back) => pose.anchors[`grip-${side}`]!.at.x - pose.bones[`upper-arm-${side}`]!.frame.o.x;
      expect(offset(close)).toBeLessThan(-0.15);
      expect(offset(back)).toBeLessThan(-0.3);
      expect(offset(readPose)).toBeGreaterThan(0.15);
      expect(offset(up)).toBeGreaterThan(0.2);
      expect(up.anchors[`grip-${side}`]!.at.y - back.anchors[`grip-${side}`]!.at.y).toBeGreaterThan(0.6);
    }
    expect(swing.contract.contactAnchor).toBe("swing-block-ball-centre");
    expect(swing.contract.contact!.heightM).toBeCloseTo(readBlock.contract.contact!.heightM, 3);
    expect(swing.contract.contact!.leftM).toBeCloseTo(readBlock.contract.contact!.leftM, 3);
    expect(Math.abs(swing.contract.contact!.forwardM - readBlock.contract.contact!.forwardM)).toBeLessThan(0.006);
    expect(swing.contract.contactS).toBe(readBlock.contract.contactS);
  });
  it("locates the beach block ball centre in front of the striking palm", () => {
    const { id, contract } = playedBy("block-single-read", "beach");
    const asset = read(humans, ASSETS.beach, "🔣️.json").asset;
    const anchors = evaluate(asset, { kind: "clip", clip: id, timeS: contract.contactS! }).anchors;
    const hand = anchors["contact-hitting-hand"]!;
    expect(contract.contactAnchor).toBe("block-ball-centre");
    expect(contract.contact!.forwardM - hand.at.x).toBeCloseTo(0.12984, 3);
    expect(contract.contact!.heightM).toBeCloseTo(hand.at.y, 3);
    expect(contract.contact!.leftM).toBeCloseTo(hand.z, 3);
  });
  it("aliases name clips that exist and only fill gaps", () => {
    for (const a of ALIASES.aliases) {
      for (const d of a.discipline === "both" ? (["indoor", "beach"] as const) : [a.discipline]) {
        expect(DERIVED.players[d].clips[a.use], `${a.clip} -> ${a.use} ${d}`).toBeDefined();
        expect(DERIVED.players[d].clips[a.clip], `${a.clip} is a gap in ${d}`).toBeUndefined();
      }
    }
  });
  it.each(["indoor", "beach"] as const)("steps and swings through a low underhand contact on %s", (discipline) => {
    const { id, contract } = playedBy("serve-underhand", discipline);
    expect(id).toBe("underhand-serve");
    expect(playedBy("serve-float", discipline).id).toBe("float-serve");
    const asset = read(humans, ASSETS[discipline], "🔣️.json").asset;
    const at = (timeS: number) => evaluate(asset, { kind: "clip", clip: id, timeS }).anchors;
    const start = at(0), step = at(0.48), back = at(0.72), hit = at(contract.contactS!), follow = at(1.17);
    expect(step["contact-l"]!.at.y).toBeGreaterThan(0.045);
    expect(hit["contact-l"]!.at.x - start["contact-l"]!.at.x).toBeGreaterThan(0.3);
    for (const pose of [start, step, back, hit, follow]) {
      expect(Math.abs(pose["contact-r"]!.at.y)).toBeLessThan(0.015);
      expect(Math.abs(pose["contact-r"]!.at.x - start["contact-r"]!.at.x)).toBeLessThan(0.015);
    }
    expect(Math.abs(hit["contact-l"]!.at.y)).toBeLessThan(0.015);
    expect(hit["grip-r"]!.at.x - back["grip-r"]!.at.x).toBeGreaterThan(0.65);
    expect(follow["grip-r"]!.at.y - hit["grip-r"]!.at.y).toBeGreaterThan(0.3);
  });
  it.each(["indoor", "beach"] as const)("meets the bent knuckles for a pokey on %s", (discipline) => {
    const { id, contract } = playedBy("attack-pokey", discipline);
    expect(id).toBe("pokey");
    expect(contract.contactAnchor).toBe("ball-knuckles-r");
    expect(contract.contactS!).toBeGreaterThan(contract.takeoffS!);
    expect(contract.contactS!).toBeLessThan(contract.landingS!);
  });
  it.each(["indoor", "beach"] as const)("%s slides the right palm under a pancake", (discipline) => {
    const { id, contract } = playedBy("dig-pancake", discipline);
    expect(id).toBe("pancake");
    const { asset } = read(humans, ASSETS[discipline], "🔣️.json");
    const at = (timeS: number) => evaluate(asset, { kind: "clip", clip: id, timeS });
    const contact = at(contract.contactS!);
    expect(contact.bones["hand-r"]!.frame.w.y).toBeLessThan(-0.96);
    expect(Math.abs(contact.bones["hand-r"]!.frame.u.y)).toBeLessThan(0.20);
    const palm = contact.anchors["pancake-palm-r"]!;
    expect(palm.at.y).toBeGreaterThanOrEqual(0);
    expect(palm.at.y).toBeLessThan(0.028);
    expect(palm.at.x - at(0.75).anchors["pancake-palm-r"]!.at.x).toBeGreaterThan(0.035);
    expect(palm.at.x - contact.anchors["grip-l"]!.at.x).toBeGreaterThan(0.05);
    expect(contract.contactAnchor).toBe("ball-dorsum-r");
  });
  it("both players play the back set with a clip of their own", () => {
    for (const d of ["indoor", "beach"] as const) {
      const p = playedBy("set-hand-back", d);
      expect(p.id).toBe("back-set");
      expect(p.turnRad).toBe(0);
    }
  });
});

describe("ball events obey the clips", () => {
  const clips = (d: "indoor" | "beach") => DERIVED.players[d].clips;
  it("indoor spike and jump serve touch the ball at the apex of the flight near 3.09 m, the beach spike lower", () => {
    const s = clips("indoor")["approach-spike"]!;
    expect(s.contact!.heightM).toBeGreaterThan(3.05);
    expect(s.contact!.heightM).toBeLessThan(3.15);
    expect(s.takeoffS!).toBeLessThan(s.contactS!);
    expect(s.contactS!).toBeLessThan(s.landingS!);
    expect(clips("indoor")["jump-serve"]!.contact!.heightM).toBeGreaterThan(3.05);
    const b = clips("beach")["approach-spike"]!;
    expect(b.contact!.heightM).toBeGreaterThan(2.55);
    expect(b.contact!.heightM).toBeLessThan(b.contact!.heightM + 1);
    expect(b.contact!.heightM).toBeLessThan(s.contact!.heightM - 0.3);
  });
  it("serves release the ball before they touch it and hold it on the release anchor", () => {
    for (const d of ["indoor", "beach"] as const) for (const [id, c] of Object.entries(clips(d))) {
      if (c.releaseS === undefined) continue;
      expect(c.releaseS, `${d} ${id}`).toBeLessThan(c.contactS!);
      expect(c.hold!.forwardM.length, `${d} ${id}`).toBeGreaterThan(2);
      expect(c.release!.heightM, `${d} ${id}`).toBeGreaterThan(0.5);
    }
  });
  it("the pelvis starts at rest of the travel and moves forward in an approach", () => {
    for (const d of ["indoor", "beach"] as const) {
      const s = clips(d)["approach-spike"]!;
      expect(s.travel!.forwardM[0]).toBe(0);
      expect(Math.max(...s.travel!.forwardM)).toBeGreaterThan(1.8);
    }
  });
  it("one-sided clips are the digs; a mirrored dig reaches to the other side", () => {
    const one = (d: "indoor" | "beach") => Object.entries(clips(d)).filter(([, c]) => !c.loop && mirrorable(c)).map(([id]) => id);
    expect(one("indoor")).toEqual(["dig"]);
    expect(one("beach").sort()).toEqual(["dig", "sky-ball-serve"]);
    const dig = clips("indoor")["dig"]!;
    const at = { x: 1, y: 0, z: 2 };
    const a = contactAt({ x: 0, y: 0, z: 0 }, 0, dig, false), b = contactAt({ x: 0, y: 0, z: 0 }, 0, dig, true);
    expect(a.z).toBeCloseTo(-b.z, 12);
    expect(a.x).toBeCloseTo(b.x, 12);
    const court = courtFor(at, 0.7, dig, true);
    const back = contactAt(court, 0.7, dig, true);
    expect([back.x, back.z]).toEqual([expect.closeTo(at.x, 12), expect.closeTo(at.z, 12)]);
  });
  it("the travel keeps the ball on the court point plus the clip frame at every instant", () => {
    const c = clips("indoor")["approach-spike"]!, court = { x: -6, y: 0, z: 1 };
    const end = positionAt(court, Math.PI / 2, c, c.durationS);
    expect(end.x).toBeCloseTo(court.x + 0.03, 2);
    expect(end.z).toBeCloseTo(court.z + 2.8, 2);
    expect(travelAt(c, c.contactS!).forwardM).toBeGreaterThan(2.5);
  });
});

describe("the figure bake removes exactly the contract's travel", () => {
  it("in-place travel of the baked clips equals the derived court path to 2 mm", async () => {
    for (const d of ["indoor", "beach"] as const) {
      const asset = (await loadStaffage(undefined, undefined, new Set([ASSETS[d]]))).assets[0]!;
      const model = await loadFigure({ asset, scale: 500, clips: ["approach-spike", "dig"] });
      for (const id of ["approach-spike", "dig"]) {
        const baked = await bakeClip(model, id), c = DERIVED.players[d].clips[id]!;
        expect(baked.frames).toBe(c.travel!.forwardM.length);
        for (let f = 0; f < baked.frames; f++) {
          expect(baked.travel[f * 2 + 1]!, `${d} ${id} ahead ${f}`).toBeCloseTo(c.travel!.forwardM[f]!, 2);
          expect(baked.travel[f * 2]!, `${d} ${id} left ${f}`).toBeCloseTo(c.travel!.leftM[f]!, 2);
        }
      }
    }
  }, 240_000);
});

describe("court-space stance", () => {
  for (const discipline of ["indoor", "beach"] as const) {
    it(`keeps the ${discipline} support foot planted in the simulator and the standalone player`, () => {
      const { asset } = read(humans, ASSETS[discipline], "🔣️.json");
      const contracts = DERIVED.players[discipline].clips;
      for (const clip of asset.clips) {
        if (!clip.inPlaceVelocity) continue;
        const gait = contracts[clip.id === "swing-block-close" ? "crossover-left" : clip.id]!.gait!;
        for (const span of clip.contacts) {
          const start = evaluateDrawing(asset, { kind: "clip", clip: clip.id, timeS: span.fromS }).anchors[span.anchor]!;
          const samples = Math.ceil(100 * (span.toS - span.fromS));
          let worstSlip = 0;
          for (let frame = 0; frame <= samples; frame++) {
            const dt = (span.toS - span.fromS) * frame / samples;
            const source = { kind: "clip" as const, clip: clip.id, timeS: span.fromS + dt };
            const local = evaluateDrawing(asset, source).anchors[span.anchor]!;
            const standalone = evaluateDrawing(asset, { ...source, space: "world" }).anchors[span.anchor]!;
            const x = local.at.x + gait.forwardMS * source.timeS, z = local.z + gait.leftMS * source.timeS;
            worstSlip = Math.max(worstSlip, Math.hypot(local.at.x - start.at.x + dt * gait.forwardMS, local.z - start.z + dt * gait.leftMS), Math.hypot(standalone.at.x - x, standalone.z - z));
          }
          expect(worstSlip, `${clip.id} ${span.anchor} ${span.fromS}`).toBeLessThan(0.005);
        }
      }
    });
  }
});
