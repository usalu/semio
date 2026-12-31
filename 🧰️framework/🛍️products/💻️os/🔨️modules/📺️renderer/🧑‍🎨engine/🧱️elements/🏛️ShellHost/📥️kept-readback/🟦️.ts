/** 📥️ Reuses a verified first load only for the exact current folder read-back. */
import { hostContinuations } from "@semio-tech/framework/async/continuation";

export type LoadedArchiveWitnessV1 = Readonly<{ bytes: Uint8Array; documentId: string; instanceId: number; plugin: object; current: () => boolean }>;
const COMPARE_BYTES_PER_TURN = 65_536;

/** 🪪️ Compares exact bytes under both owners; retirement stops rather than loading into a stale instance. */
export async function matchLoadedArchiveV1(loaded: LoadedArchiveWitnessV1, incoming: LoadedArchiveWitnessV1, yieldTurn: () => Promise<void> = hostContinuations.yieldContinuation): Promise<"same" | "different" | "retired"> {
  const current = () => loaded.current() && incoming.current();
  if (!current()) return "retired";
  if (loaded.documentId !== incoming.documentId || loaded.instanceId !== incoming.instanceId || loaded.plugin !== incoming.plugin || loaded.bytes.length !== incoming.bytes.length) return "different";
  for (let offset = 0; offset < loaded.bytes.length; offset += COMPARE_BYTES_PER_TURN) {
    const end = Math.min(offset + COMPARE_BYTES_PER_TURN, loaded.bytes.length);
    for (let index = offset; index < end; index++) if (loaded.bytes[index] !== incoming.bytes[index]) return "different";
    if (end < loaded.bytes.length) {
      await yieldTurn();
      if (!current()) return "retired";
    }
  }
  return current() ? "same" : "retired";
}

/** 🚪️ Runs the normal replacement lifecycle around either exact reuse or the native load. */
export async function loadKeptReadbackV1(
  loaded: LoadedArchiveWitnessV1 | undefined, incoming: LoadedArchiveWitnessV1,
  lifecycle: (choose?: (native: () => Promise<void>) => Promise<void>) => Promise<boolean>,
  identity: () => Promise<void>, verify: () => Promise<boolean>, invalidate: () => void,
): Promise<boolean> {
  const choose = loaded === undefined ? undefined : async (native: () => Promise<void>): Promise<void> => {
    const match = await matchLoadedArchiveV1(loaded, incoming);
    if (match === "retired" || !loaded.current() || !incoming.current()) return invalidate();
    if (match === "different") {
      await native();
      if (!loaded.current() || !incoming.current()) invalidate();
      return;
    }
    await identity();
    if (!loaded.current() || !incoming.current()) return invalidate();
  };
  if (!(await lifecycle(choose))) return false;
  if (loaded !== undefined && (!loaded.current() || !incoming.current())) { invalidate(); return false; }
  if (!(await verify())) return false;
  if (loaded !== undefined && (!loaded.current() || !incoming.current())) { invalidate(); return false; }
  return true;
}
