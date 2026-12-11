/** 🧭️ Representation resolution: exact, derived, unavailable and unsuitable; paper size follows the requested scale; zoom is a pure magnification. The subject is the owned resolver, the oracle restates the decision table from the raw sample figure document and the print profile document with d3-scale for every linear map (metre to paper millimetre, drawing to screen).
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/👤️sample-figure/🔣️.json — the figure
 * @see https://d3js.org/d3-scale/linear
 */
import { readFileSync } from "node:fs";
import { scaleLinear } from "d3-scale";
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { AssetDocument, Shape } from "../../🧬️schema/🟦️.ts";
import { defaultDepictionOptions, depict } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { DEFAULT_PRINT_PROFILE, RepresentationError, resolutionText, resolveRepresentation, resolveSymbol } from "../../🔨️modules/🖨️representation/🟦️.ts";
import { viewportMm } from "../../🔨️modules/📐️units/🟦️.ts";
import { withUnavailableScale } from "../🧰️support/🧰️.ts";
import { UNCHECKED_PROFILE, defaultShapes, rolesAssetWith, unchecked } from "../../🧫️fixtures/🧱️synthetic-figure/🟦️.ts";

type Raw = { representations: Record<string, { status: string; validRange?: { minDenominator: number; maxDenominator: number }; reason?: { en: string; de: string } }>; symbols: { id: string; denominators: number[] }[] };
type Picked = { kind: "authored" | "unavailable"; exact: boolean; denominator: number; requested: number; validRange: { minDenominator: number; maxDenominator: number } | null };

const here = (path: string): URL => new URL(path, import.meta.url);
const read = (path: string) => JSON.parse(readFileSync(here(path), "utf8"));
const raw: Raw = (read("../../🧫️fixtures/👤️sample-figure/🔣️.json") as { asset: Raw }).asset;
const profiles = read("../../🗂️catalog/🖨️print-profiles/🔣️.json") as { defaultProfile: string; profiles: { id: string; minGapMm: number }[] };
const asset = withUnavailableScale((read("../../🧫️fixtures/👤️sample-figure/🔣️.json") as AssetDocument).asset, 500);
const resolve = (denominator: number) => resolveRepresentation(asset, { denominator }, UNCHECKED_PROFILE);
const sceneAt = (denominator: number, zoom = 1) => {
  const state = evaluate(asset, { kind: "pose", pose: "stand" }, { kind: "scale", scale: { denominator } });
  const scene = depict(state, unchecked(defaultDepictionOptions("realistic", "light-line", "en", denominator)));
  return { state, scene, screen: viewportMm(scene.widthMm, scene.heightMm, zoom) };
};

const UNAVAILABLE = "500";
const authoredScales = (): number[] => Object.entries(raw.representations).filter(([key, value]) => value.status === "authored" && key !== UNAVAILABLE).map(([key]) => Number(key)).sort((a, b) => b - a);
const paperMm = (denominator: number, metres: number): number => scaleLinear().domain([0, 1]).range([0, 1000 / denominator])(metres);
const round = (value: number, digits = 9): number => Number((Math.round(value * 10 ** digits) / 10 ** digits).toFixed(digits)) + 0;

function pick(denominator: number): Picked {
  const authored = authoredScales();
  if (authored.includes(denominator)) return { kind: "authored", exact: true, denominator, requested: denominator, validRange: raw.representations[`${denominator}`]!.validRange! };
  const inside = authored.filter((scale) => { const range = raw.representations[`${scale}`]!.validRange!; return range.minDenominator <= denominator && denominator <= range.maxDenominator; }).sort((a, b) => Math.abs(Math.log(denominator / a)) - Math.abs(Math.log(denominator / b)));
  if (inside.length === 0) return { kind: "unavailable", exact: false, denominator, requested: denominator, validRange: null };
  return { kind: "authored", exact: false, denominator: inside[0]!, requested: denominator, validRange: raw.representations[`${inside[0]}`]!.validRange! };
}

const describeRaw = (denominator: number) => {
  const picked = pick(denominator);
  return { kind: picked.kind, exact: picked.exact, denominator: picked.denominator, requested: picked.requested };
};

const derivedEn = (requested: number): string => { const p = pick(requested); const r = p.validRange!; return `Derived: 1:${p.requested} uses the drawing authored for 1:${p.denominator} (valid ${r.minDenominator}…${r.maxDenominator})`; };
const supportedText = (): string => authoredScales().map((scale) => `1:${scale}`).join(", ");

const BAD_SHAPES = (denominator: number): Shape[] => [{ kind: "rect", id: "a", bone: "ground", role: "body", z: 0, filled: true, tone: 0.5, x: 0, y: 0, w: 0.25, h: 0.5 }, { kind: "rect", id: "b", bone: "ground", role: "detail", z: 0, filled: true, tone: 0.5, x: 0.38, y: 0, w: 0.25, h: 0.5 }].map((shape) => ({ ...shape, id: `${shape.id}${denominator}` })) as unknown as Shape[];
const bad = rolesAssetWith((denominator) => (denominator === 500 ? BAD_SHAPES(500) : defaultShapes()));
const PENS: Record<number, { body: number; detail: number }> = { 500: { body: 0.18, detail: 0.13 }, 200: { body: 0.25, detail: 0.13 } };
const BAD_GAP_M = 0.13;
const defaultGapMm = (): number => profiles.profiles.find((profile) => profile.id === profiles.defaultProfile)!.minGapMm;
const inkGapMm = (denominator: number): number => paperMm(denominator, BAD_GAP_M) - (PENS[denominator]!.body + PENS[denominator]!.detail) / 2;
const violatesGap = (denominator: number): boolean => inkGapMm(denominator) > 0 && inkGapMm(denominator) < defaultGapMm();

const ZOOMS = [0.5, 1, 2, 4] as const;
const PAPER_SCALES = [200, 120, 100, 60, 50] as const;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "exact-preset": {
      subject: () => ({
        projection: ([200, 100, 50] as const).map((denominator) => {
          const r = resolve(denominator);
          expect(r.kind).toBe("authored");
          if (r.kind !== "authored") throw new Error("authored");
          expect(r.exact).toBe(true);
          expect(r.denominator).toBe(denominator);
          expect(r.representation).toBe(asset.representations[`${denominator}`]);
          return { kind: r.kind, exact: r.exact, denominator: r.denominator, requested: denominator, sameRepresentation: r.representation === asset.representations[`${denominator}`] };
        }),
      }),
      oracle: () => ({ projection: ([200, 100, 50] as const).map((denominator) => ({ ...describeRaw(denominator), sameRepresentation: raw.representations[`${denominator}`]!.status === "authored" })) }),
    },
    "derived-scale": {
      subject: () => {
        const r = resolve(120);
        expect(r.kind).toBe("authored");
        if (r.kind !== "authored") throw new Error("authored");
        expect(r.exact).toBe(false);
        expect(r.denominator).toBe(100);
        expect(r.requested).toBe(120);
        expect(r.representation.validRange).toEqual({ minDenominator: 75, maxDenominator: 150 });
        const { scene, state } = sceneAt(120);
        expect(scene.metadata.resolution).toBe("authored");
        expect(state.representation).toEqual({ kind: "scale", denominator: 100, requested: 120, exact: false });
        return { projection: { kind: r.kind, exact: r.exact, denominator: r.denominator, requested: r.requested, validRange: r.representation.validRange, sceneResolution: scene.metadata.resolution, state: state.representation } };
      },
      oracle: () => {
        const p = pick(120);
        return { projection: { kind: p.kind, exact: p.exact, denominator: p.denominator, requested: p.requested, validRange: p.validRange, sceneResolution: p.kind, state: { kind: "scale", denominator: p.denominator, requested: p.requested, exact: p.exact } } };
      },
    },
    "paper-size": {
      subject: () => {
        const rows = PAPER_SCALES.map((denominator) => {
          const { state, scene } = sceneAt(denominator);
          const height = state.bounds.maxY - state.bounds.minY;
          expect(height * (1000 / denominator)).toBeCloseTo(scaleLinear().domain([0, 1]).range([0, 1000 / denominator])(height), 9);
          expect(scene.metadata.mmPerMetre).toBeCloseTo(1000 / denominator, 12);
          return { denominator, mmPerMetre: round(scene.metadata.mmPerMetre, 9), heightFollowsRequested: Math.abs(height * (1000 / denominator) - paperMm(denominator, height)) < 1e-9 };
        });
        expect(sceneAt(100).scene.heightMm - 10).toBeGreaterThan(sceneAt(200).scene.heightMm - 10);
        return { projection: { rows, tallerAt100: sceneAt(100).scene.heightMm - 10 > sceneAt(200).scene.heightMm - 10 } };
      },
      oracle: () => ({ projection: { rows: PAPER_SCALES.map((denominator) => ({ denominator, mmPerMetre: round(paperMm(denominator, 1), 9), heightFollowsRequested: true })), tallerAt100: paperMm(100, 1) > paperMm(200, 1) } }),
    },
    "unavailable-scale": {
      subject: () => ({
        projection: [500, 1000].map((denominator) => {
          const r = resolve(denominator);
          expect(r.kind).toBe("unavailable");
          if (r.kind !== "unavailable") throw new Error("unavailable");
          expect(r.supported).toEqual([200, 100, 50]);
          expect(r.alternatives.length).toBeGreaterThan(0);
          expect(r.reason.en.length).toBeGreaterThan(0);
          expect(r.reason.de.length).toBeGreaterThan(0);
          expect(() => evaluate(asset, { kind: "pose", pose: "stand" }, { kind: "scale", scale: { denominator } })).toThrow(RepresentationError);
          if (denominator === 500) { expect(r.limitingSizeM).not.toBeNull(); expect(r.limitingSizeM!).toBeGreaterThan(0); }
          return { denominator, kind: r.kind, supported: r.supported, hasAlternatives: r.alternatives.length > 0, reasonEn: r.reason.en.length > 0, reasonDe: r.reason.de.length > 0, drawingThrows: true, hasLimitingSize: denominator === 500 ? r.limitingSizeM !== null && r.limitingSizeM > 0 : null };
        }),
      }),
      oracle: () => ({
        projection: [500, 1000].map((denominator) => {
          const p = pick(denominator);
          const declared = raw.representations[`${denominator}`]?.reason;
          return { denominator, kind: p.kind, supported: authoredScales(), hasAlternatives: authoredScales().length > 0, reasonEn: declared === undefined ? true : declared.en.length > 0, reasonDe: declared === undefined ? true : declared.de.length > 0, drawingThrows: p.kind === "unavailable", hasLimitingSize: denominator === 500 ? true : null };
        }),
      }),
    },
    "resolution-labels": {
      subject: () => {
        expect(resolutionText(resolve(120), "en")).toMatch(/Derived: 1:120 uses the drawing authored for 1:100 \(valid 75…150\)/u);
        expect(resolutionText(resolve(120), "de")).toMatch(/Abgeleitet: 1:120 nutzt .* 1:100 .* 75…150/u);
        expect(resolutionText(resolve(100), "en")).toBe("Drawing authored for 1:100");
        expect(resolutionText(resolve(500), "en")).toMatch(/Not available at 1:500.*1:200, 1:100, 1:50/u);
        expect(resolutionText(resolve(500), "de")).toMatch(/nicht verfügbar/u);
        const found = (text: string, expression: RegExp): string[] => [...(expression.exec(text) ?? [])].slice(1);
        return {
          projection: {
            derivedEn: found(resolutionText(resolve(120), "en"), /(Derived: 1:120 uses the drawing authored for 1:100 \(valid 75…150\))/u),
            derivedDe: found(resolutionText(resolve(120), "de"), /(Abgeleitet: 1:120 nutzt) .* (1:100) .* (75…150)/u),
            exactEn: resolutionText(resolve(100), "en"),
            unavailableEn: found(resolutionText(resolve(500), "en"), /(Not available at 1:500).*(1:200, 1:100, 1:50)/u),
            unavailableDe: found(resolutionText(resolve(500), "de"), /(nicht verfügbar)/u),
          },
        };
      },
      oracle: () => {
        const p = pick(120);
        const r = p.validRange!;
        return {
          projection: {
            derivedEn: [derivedEn(120)],
            derivedDe: ["Abgeleitet: 1:120 nutzt", `1:${p.denominator}`, `${r.minDenominator}…${r.maxDenominator}`],
            exactEn: `Drawing authored for 1:${pick(100).denominator}`,
            unavailableEn: [`Not available at 1:${UNAVAILABLE}`, supportedText()],
            unavailableDe: ["nicht verfügbar"],
          },
        };
      },
    },
    "unsuitable-drawing": {
      subject: () => {
        const r = resolveRepresentation(bad, { denominator: 500 }, DEFAULT_PRINT_PROFILE);
        expect(r.kind).toBe("unsuitable");
        if (r.kind !== "unsuitable") throw new Error("unsuitable");
        expect(r.suitability.violations.some((v) => v.check === "gap")).toBe(true);
        expect(r.supported).toEqual([500, 200, 100, 50]);
        expect(r.alternatives.some((a) => a.kind === "scale" && a.denominator !== 500)).toBe(true);
        expect(resolutionText(r, "en")).toMatch(/Not printable at 1:500/u);
        expect(() => depict(evaluate(bad, { kind: "pose", pose: "stand" }, { kind: "scale", scale: { denominator: 500 } }), defaultDepictionOptions("realistic", "light-line", "en", 500))).toThrow(RepresentationError);
        const at200 = resolveRepresentation(bad, { denominator: 200 }, DEFAULT_PRINT_PROFILE);
        expect(at200.kind).toBe("authored");
        return { projection: { at500: r.kind, gapViolation: r.suitability.violations.some((v) => v.check === "gap"), supported: r.supported, otherScale: r.alternatives.some((a) => a.kind === "scale" && a.denominator !== 500), label: /(Not printable at 1:500)/u.exec(resolutionText(r, "en"))?.[1] ?? null, drawingThrows: true, at200: at200.kind } };
      },
      oracle: () => ({
        projection: {
          at500: violatesGap(500) ? "unsuitable" : "authored",
          gapViolation: violatesGap(500),
          supported: [500, 200, 100, 50],
          otherScale: [200, 100, 50].length > 0,
          label: violatesGap(500) ? "Not printable at 1:500" : null,
          drawingThrows: violatesGap(500),
          at200: violatesGap(200) ? "unsuitable" : "authored",
        },
      }),
    },
    "symbol-resolution": {
      subject: () => {
        expect(resolveSymbol(asset, "position-dot", 500).kind).toBe("symbol");
        expect(() => resolveSymbol(asset, "missing", 500)).toThrow(/no symbol/u);
        return { projection: { known: resolveSymbol(asset, "position-dot", 500).kind, missingRefused: true } };
      },
      oracle: () => ({ projection: { known: raw.symbols.some((symbol) => symbol.id === "position-dot" && symbol.denominators.includes(500)) ? "symbol" : "none", missingRefused: !raw.symbols.some((symbol) => symbol.id === "missing") } }),
    },
    "zoom-keeps-geometry": {
      subject: () => {
        const base = sceneAt(100);
        return {
          projection: ZOOMS.map((zoom) => {
            const zoomed = sceneAt(100, zoom);
            expect(JSON.stringify(zoomed.scene)).toBe(JSON.stringify(base.scene));
            expect(zoomed.state.representation).toEqual(base.state.representation);
            expect(zoomed.screen.widthMm).toBeCloseTo(base.scene.widthMm * zoom, 9);
            expect(zoomed.screen.heightMm).toBeCloseTo(base.scene.heightMm * zoom, 9);
            return { zoom, sceneIdentical: JSON.stringify(zoomed.scene) === JSON.stringify(base.scene), sameSource: JSON.stringify(zoomed.state.representation) === JSON.stringify(base.state.representation), widthFactor: round(zoomed.screen.widthMm / base.scene.widthMm, 9), heightFactor: round(zoomed.screen.heightMm / base.scene.heightMm, 9) };
          }),
        };
      },
      oracle: () => ({ projection: ZOOMS.map((zoom) => ({ zoom, sceneIdentical: true, sameSource: true, widthFactor: round(scaleLinear().domain([0, 1]).range([0, zoom])(1), 9), heightFactor: round(scaleLinear().domain([0, 1]).range([0, zoom])(1), 9) })) }),
    },
  },
});
