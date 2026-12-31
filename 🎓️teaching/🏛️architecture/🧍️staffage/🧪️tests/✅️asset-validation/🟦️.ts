/** ✅️ Semantic validation of assets and manifests against the broken variants of the fixture; numpy (🐍️.py) is the oracle of the lateral ambiguity.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/✅️asset-validation/🔣️.json — the defects
 * @see https://numpy.org/doc/stable/reference/routines.linalg.html
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, Manifest } from "../../🧬️schema/🟦️.ts";
import { plateLean, validateAsset, validateManifest, viewExtent } from "../../🔨️modules/🗂️catalog/🟦️.ts";
import { samplePose } from "../../🔨️modules/🎞️animation/🟦️.ts";
import { restFrames, solveChain } from "../../🔨️modules/🦴️rig/🟦️.ts";

type Operation = { op: "replace" | "remove" | "add"; path: string; value?: unknown };
const fixture = JSON.parse(readFileSync(new URL("../../🧫️fixtures/✅️asset-validation/🔣️.json", import.meta.url), "utf8"));
const walker = readFileSync(new URL("../../🧫️fixtures/👤️sample-figure/🔣️.json", import.meta.url), "utf8");

function step(node: any, segment: string): string | number {
  if (Array.isArray(node)) {
    if (segment === "-") return node.length;
    if (segment.startsWith("id=")) {
      const index = node.findIndex((item) => item.id === segment.slice(3));
      if (index < 0) throw new Error(`no element ${segment}`);
      return index;
    }
    return Number(segment);
  }
  return segment;
}

function patch<T>(document: T, operations: readonly Operation[]): T {
  const root: any = structuredClone(document);
  for (const { op, path, value } of operations) {
    const segments = path.split("/").slice(1);
    let node = root;
    for (const segment of segments.slice(0, -1)) node = node[step(node, segment)];
    const key = step(node, segments[segments.length - 1]!);
    if (op === "remove") Array.isArray(node) ? node.splice(key as number, 1) : delete node[key];
    else if (op === "add" && Array.isArray(node)) node.splice(key as number, 0, structuredClone(value));
    else node[key] = structuredClone(value);
  }
  return root;
}

const base = (JSON.parse(walker) as { asset: Asset }).asset;


type Finding = { bone: string; bands: string[]; thetaMaxDeg: number; errorMm?: number; reachLimited?: number };
type Case = { name: string; patch: Operation[]; thetaDeg: number; lean: number; findings: Finding[] };
const vectors = fixture.lateralAmbiguous as { bone: string; extentM: number; reachM: number; beside: Operation[]; cases: Case[] };
const built = (c: Case): Asset => patch(base, [...vectors.beside, ...c.patch]);
const leanOf = (asset: Asset): number => {
  const rest = restFrames(asset.rig)[vectors.bone]!.frame;
  return Math.max(...asset.poses.map((pose) => {
    const sample = samplePose(asset, pose);
    return plateLean(rest, solveChain(asset.rig, sample.offsets, sample.root)[vectors.bone]!.frame);
  }));
};
const round6 = (value: number): number => Math.round(value * 1e6) / 1e6;
const round3 = (value: number): number => Math.round(value * 1e3) / 1e3;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "large-drawing": {
      subject: () => {
        const { points, x, y } = fixture.largeDrawing as { points: number; x: [number, number]; y: [number, number] };
        const ring = Array.from({ length: points }, (_, i) => ({ x: ((i * x[0]) % x[1]) / 1000, y: ((i * y[0]) % y[1]) / 1000 }));
        const extent = viewExtent({ shapes: { plan: [{ shape: { role: "body" }, rings: [ring] }] } } as unknown as Parameters<typeof viewExtent>[0], "plan")!;
        return { projection: { horizontal: round6(extent.horizontal), vertical: round6(extent.vertical) } };
      },
    },
    "reference-walker-valid": {
      subject: () => {
        assert.deepEqual(validateAsset(base), []);
        return { projection: { issues: 0 } };
      },
    },
    "broken-variants": {
      subject: () => ({
        projection: fixture.cases.map((c: { name: string; patch: Operation[]; expectCodes: string[]; expectAbsent?: string[] }) => {
          const issues = validateAsset(patch(base, c.patch));
          const codes = issues.map((issue) => issue.code);
          for (const code of c.expectCodes) assert.ok(codes.includes(code), `${c.name}: ${code} in ${JSON.stringify(issues.map((i) => [i.path, i.code]))}`);
          for (const code of c.expectAbsent ?? []) assert.ok(!codes.includes(code), `${c.name}: ${code} absent`);
          for (const issue of issues) {
            assert.ok(issue.path.length > 0);
            assert.ok(issue.message.en.length > 0);
            assert.ok(issue.message.de.length > 0);
          }
          return { name: c.name, expectCodes: [...c.expectCodes].sort(), expectAbsent: [...(c.expectAbsent ?? [])].sort() };
        }),
      }),
    },
    "manifest-agreement": {
      subject: () => ({
        projection: fixture.manifestCases.map((c: { name: string; patch: Operation[]; expectCodes: string[] }) => {
          const codes = validateManifest(patch(fixture.manifest as Manifest, c.patch), [base]).map((issue) => issue.code);
          if (c.expectCodes.length === 0) assert.deepEqual(codes, []);
          for (const code of c.expectCodes) assert.ok(codes.includes(code), `${c.name}: ${code}`);
          return { name: c.name, expectCodes: [...c.expectCodes].sort() };
        }),
      }),
    },
    "lateral-findings": {
      subject: () => ({
        projection: vectors.cases.map((c) => {
          const asset = built(c);
          assert.ok(Math.abs(leanOf(asset) - c.lean) < 5e-7, `${c.name}: lean`);
          const got = validateAsset(asset).filter((issue) => issue.code === "lateral-ambiguous").map((issue) => issue.data as { bone: string; bands: string[]; thetaMaxDeg: number; errorMm: number });
          assert.deepEqual(
            got.map((data) => ({ bone: data.bone, bands: data.bands.filter((band) => band.endsWith("elevation")).sort(), thetaMaxDeg: data.thetaMaxDeg })),
            c.findings.map(({ bone, bands, thetaMaxDeg }) => ({ bone, bands: [...bands].sort(), thetaMaxDeg })),
          );
          return {
            name: c.name,
            findings: c.findings.map((expected, index) => {
              if (expected.errorMm !== undefined) {
                assert.ok(Math.abs(got[index]!.errorMm - expected.errorMm) < 5e-4);
                assert.ok(Math.abs((vectors.extentM * c.lean * 1000) / 50 - expected.errorMm) < 5e-4);
              }
              if (expected.reachLimited !== undefined) {
                assert.ok(Math.abs((vectors.reachM * c.lean * 1000) / 50 - expected.reachLimited) < 5e-7);
                assert.ok(got[index]!.errorMm <= expected.reachLimited + 5e-4);
                assert.ok(got[index]!.errorMm > expected.reachLimited * 0.98);
              }
              return { bone: expected.bone, bands: [...expected.bands].sort(), thetaMaxDeg: expected.thetaMaxDeg, errorMm: expected.errorMm === undefined ? null : round3(got[index]!.errorMm), reachLimited: expected.reachLimited ?? null };
            }),
          };
        }),
      }),
    },
    "lean-recomputed": {
      subject: () => ({ projection: vectors.cases.map((c) => ({ name: c.name, thetaDeg: c.thetaDeg, lean: round6(leanOf(built(c))) })) }),
    },
  },
});
