import Ajv from "ajv";
import { expect, test } from "bun:test";
import { windowResourceTextDigest } from "@semio-tech/ui-contract/window-resource";
import { world3dSceneFromLanes } from "@semio-tech/framework";
import schema from "./world-commit-frontier.schema.json";
import cases from "./world-commit-frontier.cases.json";

const { worldCommittedFrontierV1, createWorldLaneVerificationV1, worldWithCommittedLaneRevisionV1 } = await import(process.env.SEMIO_WORLD_FRONTIER_MODULE!);
const base = cases[0]!.frontier;

test("authoritative World frontier matches independent canonical decimal validation", () => {
  const oracle = new Ajv({ strict: true });
  oracle.addFormat("u64-decimal", {
    type: "string",
    validate: (value: string) => {
      try { return value === BigInt(value).toString() && BigInt(value) >= 0n && BigInt(value) <= 18446744073709551615n; }
      catch { return false; }
    },
  });
  const validate = oracle.compile(schema);
  for (const row of cases) {
    expect(validate(row.frontier)).toBe(row.valid);
    const actual = worldCommittedFrontierV1(row.frontier);
    if ("source" in row.frontier) {
      expect(actual).toEqual({ revision: base.committedRevision, generation: base.committedStoreGeneration, incarnation: base.committedDocumentIncarnation });
      expect(actual).not.toHaveProperty("source");
    } else {
      expect(actual !== undefined).toBe(row.valid);
    }
  }
});

function lanes(mesh: string) {
  const instances = '[{"id":"block","meshId":"mesh"}]';
  const texts = new Map([["framework.scene.world3d.meshes", mesh], ["framework.scene.world3d.instances", instances]]);
  const ref = (lane: string, value: string) => ({ lane, bytes: Buffer.byteLength(value), hash: windowResourceTextDigest([value]) });
  const spine = { ...base, cameraJson: "{}", instancesJson: "", meshesJson: "", selectionJson: "{}", lanes: [ref("meshes", mesh), ref("instances", instances)] };
  return { spine, texts };
}

test("actual scene assembly projects the exact frontier only from the verified spine", () => {
  const { spine, texts } = lanes('[{"id":"mesh","url":"/model.glb"}]');
  const scene = world3dSceneFromLanes(spine, texts);
  const correlated = worldWithCommittedLaneRevisionV1(scene, spine, texts);
  expect(worldCommittedFrontierV1(correlated)).toEqual({ revision: base.committedRevision, generation: "31", incarnation: "7" });
  const spliced = worldWithCommittedLaneRevisionV1({ ...scene, committedDocumentIncarnation: "8" }, spine, texts);
  expect(worldCommittedFrontierV1(spliced)).toBeUndefined();
  expect(spliced.committedRevision).toBe(base.committedRevision);
  const stale = new Map(texts);
  stale.set("framework.scene.world3d.meshes", '[{"id":"mesh","url":"/other.glb"}]');
  const refused = worldWithCommittedLaneRevisionV1(scene, spine, stale);
  expect(worldCommittedFrontierV1(refused)).toBeUndefined();
  expect(refused.committedRevision).toBeUndefined();
  expect(refused.meshesJson).toBe(scene.meshesJson);
});

test("large lane verification loses authority on same-revision Store generation or incarnation replacement", () => {
  const { spine, texts } = lanes(JSON.stringify([{ id: "mesh", url: "x".repeat(75_000) }]));
  const scene = world3dSceneFromLanes(spine, texts);
  const completed = () => {
    const verification = createWorldLaneVerificationV1(spine, texts)!;
    let state;
    do { state = verification.advance(); } while (state.kind === "pending");
    expect(state.kind).toBe("verified");
    return verification;
  };
  const old = completed();
  expect(worldCommittedFrontierV1(worldWithCommittedLaneRevisionV1(scene, spine, texts, old))).toBeDefined();
  spine.committedStoreGeneration = "32";
  expect(old.matches(spine, texts)).toBeFalse();
  expect(worldCommittedFrontierV1(worldWithCommittedLaneRevisionV1(scene, spine, texts, old))).toBeUndefined();
  const next = completed();
  expect(worldCommittedFrontierV1(worldWithCommittedLaneRevisionV1(world3dSceneFromLanes(spine, texts), spine, texts, next))?.generation).toBe("32");
  spine.committedDocumentIncarnation = "8";
  expect(next.matches(spine, texts)).toBeFalse();
  const afterMount = completed();
  expect(worldCommittedFrontierV1(worldWithCommittedLaneRevisionV1(world3dSceneFromLanes(spine, texts), spine, texts, afterMount))?.incarnation).toBe("8");
});

await import(process.env.SEMIO_WORLD_FRONTIER_CONTRACT_TEST!);
