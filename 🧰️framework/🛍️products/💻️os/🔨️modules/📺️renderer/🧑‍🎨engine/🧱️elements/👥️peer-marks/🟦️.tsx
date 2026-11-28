import { useMemo, useSyncExternalStore } from "../⚛️react-port/🟦️.ts";
import { artifactPresenceRosterV1, subscribeArtifactPresenceRosterV1 } from "../👕️canvas-presence/🟦️.ts";
import { useLocalPresenceActorIdV1, usePresenceRuntimeKeyV1 } from "../👕️canvas-presence/🟦️.tsx";
import { peerMarksByTargetV1, type PeerMarkSourceV1, type PeerMarkV1 } from "./🟦️.ts";

/** 👥️ The live peer marks of `domain` for the window this hook runs in, from the document's presence roster (empty without peers, a hub or a document owner). */
export function usePeerMarksV1(domain: string | undefined, locale: string | undefined): (id: string) => readonly PeerMarkV1[] {
  const runtimeKey = usePresenceRuntimeKeyV1();
  const myActor = useLocalPresenceActorIdV1(runtimeKey);
  const roster = useSyncExternalStore(subscribeArtifactPresenceRosterV1, () => artifactPresenceRosterV1(runtimeKey), () => []);
  const marks = useMemo(() => peerMarksByTargetV1(roster as readonly PeerMarkSourceV1[], myActor, domain, locale), [roster, myActor, domain, locale]);
  return (id) => marks[id] ?? [];
}
