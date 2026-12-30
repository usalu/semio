/** 📖️ Keeps a scene's parsed rig on the viewport that owns it. */
import { useMemo } from "../../../⚛️react-port/🟦️.ts";
import { createRigLaneReader } from "../🧬️lane/🟦️.ts";

export function useRigReading(json: string | undefined, owner?: string) {
  const read = useMemo(createRigLaneReader, [owner]);
  return useMemo(() => read(json), [json, read]);
}
