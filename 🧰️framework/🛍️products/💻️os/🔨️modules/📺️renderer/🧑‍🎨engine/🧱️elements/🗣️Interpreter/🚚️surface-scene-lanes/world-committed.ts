/** 🧾️ Fences World revision correlation to bounded, matching scene lanes. */
import { hostContinuations } from "@semio-tech/framework/async/continuation";
import { createWindowResourceDigestV1, windowResourceTextDigest } from "@semio-tech/ui-contract/window-resource";
import { utf8ByteLength } from "./🟦️.ts";

const MAX_CORRELATION_LANE_BYTES = 16 * 1024;
type Cached = { revision: string; meshes: string; instances: string; meshHash: string; instanceHash: string; meshBytes: number; instanceBytes: number; valid: boolean };
const cached = new WeakMap<object, Cached>();

/** 🪪️ Returns correlation metadata only when both bounded World geometry lanes match their manifest. */
export function worldCommittedLaneRevisionV1(spine: Record<string, unknown>, texts: ReadonlyMap<string, string>): string | undefined {
  const revision = spine.committedRevision;
  if (typeof revision !== "string" || revision.length !== 64 || !/^[0-9a-f]{64}$/u.test(revision) || !Array.isArray(spine.lanes)) return undefined;
  const meshes = spine.lanes.filter((row: unknown) => row !== null && typeof row === "object" && (row as { lane?: unknown }).lane === "meshes");
  const instances = spine.lanes.filter((row: unknown) => row !== null && typeof row === "object" && (row as { lane?: unknown }).lane === "instances");
  if (meshes.length !== 1 || instances.length !== 1) return undefined;
  const mesh = meshes[0] as { bytes?: unknown; hash?: unknown }, instance = instances[0] as { bytes?: unknown; hash?: unknown };
  if (typeof mesh.bytes !== "number" || !Number.isSafeInteger(mesh.bytes) || mesh.bytes < 0 || typeof instance.bytes !== "number" || !Number.isSafeInteger(instance.bytes) || instance.bytes < 0 || mesh.bytes + instance.bytes > MAX_CORRELATION_LANE_BYTES || typeof mesh.hash !== "string" || typeof instance.hash !== "string") return undefined;
  const meshText = texts.get("framework.scene.world3d.meshes"), instanceText = texts.get("framework.scene.world3d.instances");
  if (meshText === undefined || instanceText === undefined || meshText.length + instanceText.length > MAX_CORRELATION_LANE_BYTES) return undefined;
  const prior = cached.get(spine);
  if (prior && prior.revision === revision && prior.meshes === meshText && prior.instances === instanceText && prior.meshHash === mesh.hash && prior.instanceHash === instance.hash && prior.meshBytes === mesh.bytes && prior.instanceBytes === instance.bytes) return prior.valid ? revision : undefined;
  const valid = utf8ByteLength(meshText) === mesh.bytes && utf8ByteLength(instanceText) === instance.bytes && windowResourceTextDigest([meshText]) === mesh.hash && windowResourceTextDigest([instanceText]) === instance.hash;
  cached.set(spine, { revision, meshes: meshText, instances: instanceText, meshHash: mesh.hash, instanceHash: instance.hash, meshBytes: mesh.bytes, instanceBytes: instance.bytes, valid });
  return valid ? revision : undefined;
}

/** 🪟️ Removes unmatched correlation while preserving the rendered scene and its lane text. */
export function worldWithCommittedLaneRevisionV1(scene: Record<string, unknown>, spine: Record<string, unknown>, texts: ReadonlyMap<string, string>, verification?: WorldLaneVerificationV1): Record<string, unknown> {
  if (scene.committedRevision === undefined) return scene;
  const valid = worldCommittedLaneRevisionV1(spine, texts) === scene.committedRevision || (verification?.matches(spine, texts) === true && scene.committedRevision === spine.committedRevision);
  return valid ? scene : { ...scene, committedRevision: undefined };
}


type LaneRef = { lane: string; bytes: number; hash: string };
type Capture = { spine: Record<string, unknown>; revision: string; meshRef: LaneRef; instanceRef: LaneRef; meshHash: string; instanceHash: string; meshBytes: number; instanceBytes: number; meshes: string; instances: string };
type VerificationProgress = Readonly<{ kind: "pending" | "verified" | "rejected" | "cancelled"; completedBytes: number; totalBytes: number }>;
export type WorldLaneVerificationV1 = { advance(maxUnits?: number): VerificationProgress; matches(spine: Record<string, unknown>, texts: ReadonlyMap<string, string>): boolean; cancel(): void };

function captureWorldLanes(spine: Record<string, unknown>, texts: ReadonlyMap<string, string>): Capture | undefined {
  const revision = spine.committedRevision;
  if (typeof revision !== "string" || revision.length !== 64 || !/^[0-9a-f]{64}$/u.test(revision) || !Array.isArray(spine.lanes)) return undefined;
  const meshes = spine.lanes.filter((row: unknown) => row !== null && typeof row === "object" && (row as { lane?: unknown }).lane === "meshes");
  const instances = spine.lanes.filter((row: unknown) => row !== null && typeof row === "object" && (row as { lane?: unknown }).lane === "instances");
  if (meshes.length !== 1 || instances.length !== 1) return undefined;
  const meshRef = meshes[0] as LaneRef, instanceRef = instances[0] as LaneRef;
  if (!Number.isSafeInteger(meshRef.bytes) || meshRef.bytes < 0 || !Number.isSafeInteger(instanceRef.bytes) || instanceRef.bytes < 0 || !Number.isSafeInteger(meshRef.bytes + instanceRef.bytes) || typeof meshRef.hash !== "string" || typeof instanceRef.hash !== "string") return undefined;
  const meshText = texts.get("framework.scene.world3d.meshes"), instanceText = texts.get("framework.scene.world3d.instances");
  if (meshText === undefined || instanceText === undefined) return undefined;
  return { spine, revision, meshRef, instanceRef, meshHash: meshRef.hash, instanceHash: instanceRef.hash, meshBytes: meshRef.bytes, instanceBytes: instanceRef.bytes, meshes: meshText, instances: instanceText };
}

/** 🧵️ Verifies exact borrowed lane text in bounded, cancellable UTF-8 pages. */
export function createWorldLaneVerificationV1(spine: Record<string, unknown>, texts: ReadonlyMap<string, string>): WorldLaneVerificationV1 | undefined {
  let held: Capture | undefined = captureWorldLanes(spine, texts);
  if (!held) return undefined;
  const totalBytes = held.meshBytes + held.instanceBytes, encoder = new TextEncoder();
  let digest = createWindowResourceDigestV1(), offset = 0, completedBytes = 0, laneBytes = 0, lane = 0;
  let kind: VerificationProgress["kind"] = "pending";
  const progress = (): VerificationProgress => ({ kind, completedBytes, totalBytes });
  return {
    advance(maxUnits = 4096) {
      if (kind !== "pending") return progress();
      if (!Number.isInteger(maxUnits) || maxUnits < 2 || maxUnits > 4096) throw new RangeError("invalid World lane verification budget");
      const current = held!;
      const text = lane === 0 ? current.meshes : current.instances, expectedBytes = lane === 0 ? current.meshBytes : current.instanceBytes, expectedHash = lane === 0 ? current.meshHash : current.instanceHash;
      let end = Math.min(text.length, offset + maxUnits);
      if (end < text.length && end > offset) { const high = text.charCodeAt(end - 1), low = text.charCodeAt(end); if (high >= 0xd800 && high <= 0xdbff && low >= 0xdc00 && low <= 0xdfff) end--; }
      const bytes = encoder.encode(text.slice(offset, end));
      digest.append(bytes); offset = end; laneBytes += bytes.length; completedBytes += bytes.length;
      if (laneBytes > expectedBytes) { kind = "rejected"; return progress(); }
      if (offset === text.length) {
        if (laneBytes !== expectedBytes || digest.hex() !== expectedHash) kind = "rejected";
        else if (lane === 0) { lane = 1; offset = 0; laneBytes = 0; digest = createWindowResourceDigestV1(); }
        else kind = "verified";
      }
      return progress();
    },
    matches(currentSpine, currentTexts) {
      if (kind !== "verified" || !held || currentSpine !== held.spine) return false;
      const now = captureWorldLanes(currentSpine, currentTexts);
      return !!now && now.revision === held.revision && now.meshRef === held.meshRef && now.instanceRef === held.instanceRef && now.meshHash === held.meshHash && now.instanceHash === held.instanceHash && now.meshBytes === held.meshBytes && now.instanceBytes === held.instanceBytes && now.meshes === held.meshes && now.instances === held.instances;
    },
    cancel() { held = undefined; kind = "cancelled"; },
  };
}

/** ⏳️ Advances one bounded page per host continuation and retires the captured owner on cancellation. */
export function scheduleWorldLaneVerificationV1(verifier: WorldLaneVerificationV1, onVerified: (verifier: WorldLaneVerificationV1) => void, schedule: (run: () => void) => () => void = run => hostContinuations.schedule(run, 0), onProgress?: (progress: VerificationProgress) => void): () => void {
  let active = true, finished = false;
  let cancelPending: () => void;
  const advance = () => {
    if (!active || finished) return;
    const step = verifier.advance();
    onProgress?.(step);
    if (!active) return;
    if (step.kind === "pending") cancelPending = schedule(advance);
    else if (step.kind === "verified") { finished = true; onVerified(verifier); }
    else { finished = true; verifier.cancel(); }
  };
  cancelPending = schedule(advance);
  return () => { if (!active) return; active = false; cancelPending(); verifier.cancel(); };
}
