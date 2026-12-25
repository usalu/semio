/** 🧪️ Cross-language fixture oracle — every committed remodeling mutation vector, replayed by the
 *  TypeScript twin and compared against the bytes Rust committed.
 *
 *  Every fixture is discovered under `🧫️fixtures/🧬️mutations/<slug>/<case>/` on disk; no case
 *  directory name is transcribed, because those names carry a content hash that is re-minted
 *  whenever a vector changes.
 *
 *  A vector is one of three shapes, told apart by what it commits rather than by its name:
 *  an APPLIED vector ships a `🔺️diff/🔣️.json` and an `applied` outcome; a REFUSED vector ships
 *  `🔺️diff/🚫️.absent` (the repository-wide marker for a file that is deliberately not there) and a
 *  `rejected` outcome naming the code and target its guard raises; a WARNED no-op ships an all-null
 *  diff, a `no-op` outcome and a `mutation.no-op` message, and its after-document is its
 *  before-document. All three are asserted here.
 */

import { readFileSync, readdirSync, existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import Ajv from "ajv";
import {decodeRemodelingSnapshot, remodelingSnapshotToJsonText} from "../../../🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts";
import {defaultRemodelingScene, type RemodelingSnapshot} from "../../📸️snapshot/🟦️.ts";
import {applyRemodelingDiff, remodelingDiffLanes, remodelingLane, type RemodelingContentRow} from "../../🔺️diff/🟦️.ts";
import {decodeRemodelingDiff, remodelingDiffToJsonText} from "../../../🚪️io/📝️text/🔺️diff/🔣️json/🟦️.ts";
import {REMODELING_MUTATION_TAGS, applyRemodelingMutation, remodelingMutationOutcome, meshLeafUnits, remodelingContentIsComplete} from "../../🧬️mutations/🟦️.ts";
import {decodeRemodelingMutation} from "../../../🚪️io/📝️text/🧬️mutations/🔣️json/🟦️.ts";
import {remodelingArtifactFromSnapshot, remodelingArtifactToSnapshot} from "../../🟦️.ts";
import { remodelingSnapshotFromDslText } from "../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🟦️.ts";
import {Matrix4,Quaternion,Vector3} from "three";
import regionCorners from "../../../🧪️tests/🧫️fixtures/🧊️region-corners/🔣️.json";

const here = dirname(fileURLToPath(import.meta.url));

describe("portable durable content rows", () => {
  const fixture = JSON.parse(readFileSync(join(here, "../../🔺️diff/🧪️tests/🧫️durable-content/🔣️.json"), "utf8")) as { cases: { id: string; initial: string[]; present?: boolean; rows: { operation: string; chunks?: string[]; from?: number }[]; expected?: string[]; refused?: boolean }[] };
  const bytes = (chunks: string[]) => chunks.map(chunk => new TextEncoder().encode(chunk));
  it.each(fixture.cases)("applies $id without changing the original", vector => {
    const base = defaultRemodelingScene();
    if (vector.initial.length || vector.present) base.durableArtifacts.asset = { kind: "mesh", mime: null, width: 0, height: 0, chunks: bytes(vector.initial) };
    const original = structuredClone(base);
    const rows: RemodelingContentRow[] = vector.rows.map(row => row.operation === "truncate"
      ? { row: "truncate", id: "asset", from: BigInt(row.from!) }
      : { row: "append", id: "asset", header: row.operation === "create" ? { kind: "mesh", mime: null, width: 0, height: 0 } : null, chunks: bytes(row.chunks!) });
    const apply = () => applyRemodelingDiff(remodelingLane({ durableArtifacts: { rows } }), base);
    if (vector.refused) expect(apply).toThrow();
    else expect(apply().durableArtifacts.asset?.chunks ?? []).toEqual(bytes(vector.expected!));
    expect(base).toEqual(original);
  });
});
describe("byte buffers as base64", () => {
  const law = JSON.parse(readFileSync(join(here, "../../📸️snapshot/🧮️buffers/🧫️fixtures/🔣️.json"), "utf8")) as { rows: { name: string; kind: string; hex: string[]; base64: string[]; contentId: string }[]; refused: unknown[] };
  const bytes = (hex: string) => Uint8Array.from(hex.match(/../g) ?? [], pair => Number.parseInt(pair, 16));
  const mask = (1n << 64n) - 1n;
  const turn = (word: bigint, by: bigint) => ((word << by) | (word >> (64n - by))) & mask;
  const contentId = (kind: string, leaves: Uint8Array[]) => {
    const words = [0x6c62272e07bb0142n, 0x62b821756295c58dn, 0x9e3779b185ebca87n, 0xc2b2ae3d27d4eb4fn];
    let length = 0n;
    for (const leaf of leaves) for (const value of leaf) {
      const byte = BigInt(value);
      length += 1n;
      words[0] = ((words[0]! ^ byte) * 0x00000100000001b3n) & mask;
      words[1] = ((words[1]! ^ turn(words[0]!, 17n) ^ length) * 0x9e3779b185ebca87n) & mask;
      words[2] = ((words[2]! ^ turn(words[1]!, 29n) ^ byte) * 0xc2b2ae3d27d4eb4fn) & mask;
      words[3] = ((words[3]! ^ turn(words[2]!, 41n) ^ turn(length, 7n)) * 0x165667b19e3779f9n) & mask;
    }
    const hex = (word: bigint) => word.toString(16).padStart(16, "0");
    return `remodeling-${kind === "mesh" ? "mesh" : "asset"}-${words.map(hex).join("")}-${hex(length)}`;
  };
  const snapshotWith = (chunks: unknown[]) => {
    const base = JSON.parse(remodelingSnapshotToJsonText(defaultRemodelingScene()));
    return { ...base, durableArtifacts: { asset: { kind: "mesh", mime: null, width: 0, height: 0, chunks } } };
  };
  it.each(law.rows)("$name reads and writes its base64 text and keeps its content id", row => {
    const decoded = decodeRemodelingSnapshot(snapshotWith(row.base64));
    expect(decoded.durableArtifacts.asset!.chunks).toEqual(row.hex.map(bytes));
    expect(JSON.parse(remodelingSnapshotToJsonText(decoded)).durableArtifacts.asset.chunks).toEqual(row.base64);
    expect(row.hex.map(hex => Buffer.from(hex, "hex").toString("base64"))).toEqual(row.base64);
    expect(contentId(row.kind, decoded.durableArtifacts.asset!.chunks)).toBe(row.contentId);
  });
  it.each(law.refused)("refuses %j", value => {
    expect(() => decodeRemodelingSnapshot(snapshotWith([value]))).toThrow();
  });
});
describe("packed mesh leaves", () => {
  const fixture = JSON.parse(readFileSync(join(here, "../../📸️snapshot/🕸️mesh-handles/🧫️fixtures/🔣️.json"), "utf8")) as { cases: { id: string; leaf: string; units: number | null }[]; meshes: { id: string; leaves: string[]; resolves: boolean }[] };
  const bytes = (hex: string) => Uint8Array.from(hex.match(/../g) ?? [], pair => Number.parseInt(pair, 16));
  it.each(fixture.cases)("counts the scalars of $id", vector => expect(meshLeafUnits(bytes(vector.leaf))).toBe(vector.units));
  it.each(fixture.meshes)("resolves $id as Rust does", vector => {
    const store = { packed: { kind: "mesh" as const, mime: null, width: 0, height: 0, chunks: vector.leaves.map(bytes) } };
    expect(remodelingContentIsComplete(store, "packed", "mesh", BigInt(vector.leaves.length))).toBe(vector.resolves);
  });
});
const subset = join(here, "../../..");
const mutationsRoot = join(subset, "🧬️schema/🧬️mutations");
const vectorsRoot = join(subset, "🧪️tests/🧫️fixtures/🧬️mutations");

interface Outcome {
  status: "applied" | "no-op" | "rejected";
  code?: string;
  path?: string[];
  messages?: { level: string; code: string }[];
}

interface Vector {
  slug: string;
  caseName: string;
  before: unknown;
  after: unknown;
  mutation: unknown;
  diff: unknown | null;
  outcome: Outcome;
}

const readJson = (path: string): unknown => JSON.parse(readFileSync(path, "utf8"));

/** 🔎 Globs the committed vectors as they are on disk right now. */
function discoverVectors(): Vector[] {
  const vectors: Vector[] = [];
  for (const slug of readdirSync(vectorsRoot).sort()) {
    const testsDir = join(vectorsRoot, slug);
    for (const caseName of readdirSync(testsDir).sort()) {
      const root = join(testsDir, caseName);
      if (!existsSync(join(root, "🦠️mutation/🔣️.json"))) continue;
      const diffPath = join(root, "🔺️diff/🔣️.json");
      vectors.push({
        slug,
        caseName,
        before: readJson(join(root, "📸️snapshot/⬅️before/🔣️.json")),
        after: readJson(join(root, "📸️snapshot/➡️after/🔣️.json")),
        mutation: readJson(join(root, "🦠️mutation/🔣️.json")),
        diff: existsSync(diffPath) ? readJson(diffPath) : null,
        outcome: readJson(join(root, "🎯️outcome/🔣️.json")) as Outcome,
      });
    }
  }
  return vectors;
}

const VECTORS = discoverVectors();

describe("remodeling fixture oracle", () => {
  it("binds every mutation fixture to its native case with unique identities", () => {
    const slugs = new Set(VECTORS.map((vector) => vector.slug));
    expect(slugs.size).toBe(REMODELING_MUTATION_TAGS.length);
    const identities = VECTORS.map((vector) => `${vector.slug}/${vector.caseName}`);
    expect(new Set(identities).size).toBe(identities.length);
    for (const vector of VECTORS) expect(existsSync(join(mutationsRoot, vector.slug, "🧪️tests", vector.caseName, "🦀️.rs"))).toBe(true);
  });

  it("covers every wire tag", () => {
    const covered = new Set(VECTORS.map((vector) => (vector.mutation as { mutation: string }).mutation));
    expect(REMODELING_MUTATION_TAGS.filter((tag) => !covered.has(tag))).toEqual([]);
  });

  it("carries all four vector roles for the vocabulary as a whole", () => {
    const refused = VECTORS.filter((vector) => vector.outcome.status === "rejected");
    const warned = VECTORS.filter((vector) => vector.diff !== null && remodelingDiffLanes(decodeRemodelingDiff(vector.diff)).length === 0);
    expect(refused.length).toBeGreaterThan(0);
    expect(warned.length).toBeGreaterThan(0);
    expect(new Set(refused.map((vector) => vector.slug)).size).toBeGreaterThan(20);
  });
});

describe.each(VECTORS.map((vector) => [`${vector.slug}/${vector.caseName}`, vector] as const))("%s", (_label, vector) => {
  const before = () => decodeRemodelingSnapshot(vector.before);
  const mutation = () => decodeRemodelingMutation(vector.mutation);
  const refused = vector.outcome.status === "rejected";

  it("decodes its committed quartet under total validation", () => {
    expect(() => before()).not.toThrow();
    expect(() => decodeRemodelingSnapshot(vector.after)).not.toThrow();
    expect(() => mutation()).not.toThrow();
    if (vector.diff !== null) expect(() => decodeRemodelingDiff(vector.diff)).not.toThrow();
  });

  it("applies in TypeScript to the committed after-snapshot, durableArtifacts included", () => {
    expect(applyRemodelingMutation(before(), mutation())).toEqual(decodeRemodelingSnapshot(vector.after));
  });

  it("produces the committed diff, or commits no diff at all when it refuses", () => {
    const produced = remodelingMutationOutcome(before(), mutation());
    if (refused) {
      expect(vector.diff).toBeNull();
      expect(remodelingDiffLanes(produced.diff)).toEqual([]);
      return;
    }
    expect(JSON.parse(remodelingDiffToJsonText(produced.diff))).toEqual(vector.diff);
  });

  it("declares the committed outcome status and every diagnostic it names", () => {
    const produced = remodelingMutationOutcome(before(), mutation());
    const isRefusal = produced.messages.some((message) => message.severity === "error" || message.severity === "fatal");
    expect(isRefusal ? "rejected" : remodelingDiffLanes(produced.diff).length === 0 ? "no-op" : "applied").toBe(vector.outcome.status);
    if (isRefusal) {
      expect(produced.messages.map((message) => message.code)).toEqual([vector.outcome.code]);
      expect(produced.messages[0].target).toEqual(vector.outcome.path ?? []);
      return;
    }
    expect(produced.messages.map((message) => message.code)).toEqual((vector.outcome.messages ?? []).map((message) => message.code));
  });

  it("carries the committed diff from before to after", () => {
    if (refused) {
      expect(vector.after).toEqual(vector.before);
      return;
    }
    expect(applyRemodelingDiff(decodeRemodelingDiff(vector.diff), before())).toEqual(decodeRemodelingSnapshot(vector.after));
  });

  it("writes only the lanes the committed diff writes", () => {
    const produced = remodelingMutationOutcome(before(), mutation());
    const committed = vector.diff === null ? [] : remodelingDiffLanes(decodeRemodelingDiff(vector.diff));
    expect(remodelingDiffLanes(produced.diff)).toEqual(committed);
  });

  it("round-trips both snapshots through encode/decode", () => {
    for (const json of [vector.before, vector.after]) {
      const decoded = decodeRemodelingSnapshot(json);
      expect(decodeRemodelingSnapshot(JSON.parse(remodelingSnapshotToJsonText(decoded)))).toEqual(decoded);
    }
  });

  it("re-emits the committed snapshot bytes exactly", () => {
    for (const side of ["⬅️before", "➡️after"] as const) {
      const path = join(vectorsRoot, vector.slug, vector.caseName, "📸️snapshot", side, "🔣️.json");
      expect(remodelingSnapshotToJsonText(decodeRemodelingSnapshot(readJson(path)))).toBe(readFileSync(path, "utf8").trimEnd());
    }
  });

  it("re-emits the committed diff bytes exactly", () => {
    if (refused) return;
    const path = join(vectorsRoot, vector.slug, vector.caseName, "🔺️diff", "🔣️.json");
    expect(remodelingDiffToJsonText(remodelingMutationOutcome(before(), mutation()).diff)).toBe(readFileSync(path, "utf8").trimEnd());
  });

  it("survives the artifact/snapshot round trip", () => {
    const snapshot = before();
    expect(remodelingArtifactToSnapshot(remodelingArtifactFromSnapshot(snapshot))).toEqual(snapshot);
  });
});

describe("commit-reconstruction shared vector", () => {
  const fixtures = join(subset, "🧪️tests/🧫️fixtures/🏁️commit-reconstruction");

  /** 🏁️ The feature file's shared commit vector: a sparse cloud naming durable content the document
   *  does not store, committed as the refusal its own guard raises. All three documents are schema-valid
   *  and the pair is unchanged across the refusal. */
  it("ships a schema-valid, self-consistent refusal triple", () => {
    for (const name of ["⬅️before.json", "🦠️mutation.json", "➡️after.json"]) expect(existsSync(join(fixtures, name))).toBe(true);
    const base = decodeRemodelingSnapshot(readJson(join(fixtures, "⬅️before.json")));
    expect(readJson(join(fixtures, "➡️after.json"))).toEqual(readJson(join(fixtures, "⬅️before.json")));
    expect(base.results.mesh).not.toBeNull();
  });

  it("refuses an unpublished sparse content handle with mutation.target-mismatch and moves nothing", () => {
    const base = decodeRemodelingSnapshot(readJson(join(fixtures, "⬅️before.json")));
    const commit = decodeRemodelingMutation(readJson(join(fixtures, "🦠️mutation.json")));
    const outcome = remodelingMutationOutcome(base, commit);
    expect(outcome.messages.map((message) => message.code)).toEqual(["mutation.target-mismatch"]);
    expect(applyRemodelingMutation(base, commit)).toEqual(base);
  });
});

describe("committed example assets", () => {
  const dslAssets = [join(subset, "🖼️assets/🎬️demo/🗣️.dsl.semio")];

  it.each(dslAssets)("parses %s as a remodeling document", (path) => {
    const snapshot: RemodelingSnapshot = remodelingSnapshotFromDslText(readFileSync(path, "utf8"));
    expect(snapshot.schema).toBe("remodeling.scene");
    expect(snapshot.id).toBe("remodeling");
    expect(snapshot.streams).toEqual([]);
    expect(snapshot.assets).toEqual({});
    expect(snapshot.results.mesh.source).toBe("placeholder");
    expect(snapshot.results.mesh.mesh.target.dialect).toEqual({ artifactKind: "s.stdio.semio", standard: "v1", subset: "mesh" });
  });

  it("parses the demo document to the plugin's own default scene apart from its mesh child id", () => {
    const parsed = remodelingSnapshotFromDslText(readFileSync(dslAssets[0], "utf8"));
    const scene = defaultRemodelingScene();
    expect({ ...parsed, results: { ...parsed.results, mesh: { ...parsed.results.mesh, mesh: null } } }).toEqual({ ...scene, results: { ...scene.results, mesh: { ...scene.results.mesh, mesh: null } } });
  });

  it("ships a distinct capture session snapshot", () => {
    const session = remodelingSnapshotFromDslText(readFileSync(join(subset, "✏️editor/📚️examples/🎬️demo-session/🖼️assets/🗣️.dsl.semio"), "utf8"));
    expect(session.streams.map(stream => stream.id)).toEqual(["left-capture", "right-capture"]);
    expect(session.calibration.cameras).toHaveLength(2);
    expect(decodeRemodelingSnapshot(JSON.parse(remodelingSnapshotToJsonText(session)))).toEqual(session);
  });
});

/** 🧾️ The TypeScript snapshot and independent schema validator preserve the native QC export cases. */
describe("QC export portable report", () => {
  const editor = join(subset, "✏️editor");
  const fixture = readJson(join(editor, "🎮️commands/🧾️export-qc-report/🧪️tests/🧫️cases/🔣️.json")) as { filename: string; mimeType: string; reportSchema: object; cases: { id: string; report: unknown; documentQc: unknown; effects: number }[] };
  const validate = new Ajv({ strict: true }).compile(fixture.reportSchema);

  it.each(fixture.cases)("preserves $id through the snapshot JSON twin", (vector) => {
    const base = JSON.parse(remodelingSnapshotToJsonText(defaultRemodelingScene()));
    base.results.qc = vector.report;
    const encoded = JSON.parse(remodelingSnapshotToJsonText(decodeRemodelingSnapshot(base)));
    expect(encoded.results.qc).toEqual(vector.documentQc);
    expect(vector.effects).toBe(vector.report === null ? 0 : 1);
    if (vector.report !== null) expect(validate(vector.report), JSON.stringify(validate.errors)).toBe(true);
  });

  it("describes the actual JSON download in both locales", () => {
    const manifest = readFileSync(join(editor, "📜️manifest/🦀️.rs"), "utf8");
    const description = manifest.split("\n").find((line) => line.includes(".action_describe(\"exportQcReport\""));
    expect(description?.match(/remodeling-qc-report\.json/g)).toHaveLength(2);
    expect(description).not.toContain("remodeling-qc-report.ops");
    expect(fixture.mimeType).toBe("application/json");
    expect(fixture.filename).toBe("remodeling-qc-report.json");
  });
});

//#region 🧊️Region corners
/** 🔁️ A three.js quaternion from the stored `(w, x, y, z)` order. */
const quaternion=([w,x,y,z]:number[]):Quaternion=>new Quaternion(x,y,z,w);

/** 🌍️ Corner `index` in the world: bit 0, 1 and 2 select the positive side along the box axes x, y and z. */
const corner=(index:number):number[]=>{
  const {placement,region}=regionCorners;
  const box=new Matrix4().compose(new Vector3(...region.center),quaternion(region.rotationWxyz),new Vector3(1,1,1));
  const world=new Matrix4().compose(new Vector3(...placement.translation),quaternion(placement.rotationWxyz),new Vector3(placement.scale,placement.scale,placement.scale));
  return new Vector3(...region.halfExtents.map((extent,axis)=>(index&(1<<axis)?extent:-extent))).applyMatrix4(box).applyMatrix4(world).toArray();
};

describe("region world corners",()=>{it("agree between the committed fixture and three.js",()=>{
  expect(regionCorners.corners).toHaveLength(8);
  regionCorners.corners.forEach((expected,index)=>corner(index).forEach((value,axis)=>expect(value).toBeCloseTo(expected[axis]!,9)));
});});
//#endregion 🧊️Region corners
