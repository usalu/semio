/** 🧵️ Owns a cancellable, scheduled World lane verifier for one mounted surface. */
import { useEffect, useState } from "../../⚛️react-port/🟦️.ts";
import type { SceneLaneRef } from "@semio-tech/framework";
import { createWorldLaneVerificationV1, scheduleWorldLaneVerificationV1, worldCommittedLaneRevisionV1, type WorldLaneVerificationV1 } from "../🚚️surface-scene-lanes/world-committed.ts";

type Owner = Readonly<{ store: object; id: unknown; key: unknown; schema: string }>;

export function useWorldLaneVerificationV1(spine: Record<string, unknown> | undefined, texts: ReadonlyMap<string, string> | undefined, owner: Owner): WorldLaneVerificationV1 | undefined {
  const meshes = texts?.get("framework.scene.world3d.meshes"), instances = texts?.get("framework.scene.world3d.instances");
  const refs = Array.isArray(spine?.lanes) ? spine.lanes as readonly SceneLaneRef[] : [];
  const meshRef = refs.find(ref => ref?.lane === "meshes"), instanceRef = refs.find(ref => ref?.lane === "instances");
  const [held, setHeld] = useState<{ verifier: WorldLaneVerificationV1; owner: Owner }>();
  useEffect(() => {
    if (!spine || !texts || worldCommittedLaneRevisionV1(spine, texts) !== undefined) return;
    const verifier = createWorldLaneVerificationV1(spine, texts);
    if (!verifier) return;
    return scheduleWorldLaneVerificationV1(verifier, verified => setHeld({ verifier: verified, owner }));
  }, [owner.store, owner.id, owner.key, owner.schema, spine, spine?.committedRevision, meshes, instances, meshRef, instanceRef, meshRef?.hash, meshRef?.bytes, instanceRef?.hash, instanceRef?.bytes]);
  return spine && texts && held?.owner.store === owner.store && held.owner.id === owner.id && held.owner.key === owner.key && held.owner.schema === owner.schema && held.verifier.matches(spine, texts) ? held.verifier : undefined;
}
