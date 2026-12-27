import { lstatSync, readdirSync } from "node:fs";
import { dirname } from "node:path";
import { laneIdsV1, lanePathsV1, laneRestartHeldV1, readLaneV1 } from "../../../../../../../🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";
import { unitCacheRootV1 } from "../../../../../../../🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts";

type HoldPortsV1 = Readonly<{ ids: (root: string) => readonly string[]; held: (root: string, id: string, now: number) => boolean }>;
const portsV1: HoldPortsV1 = { ids: laneIdsV1, held: laneRestartHeldV1 };

/** 🛡️ Reads the lane owner's exact unexpired restart promises before retiring their image. */
export function heldCompilerRestartLanesV1(root: string, now: number, ports: HoldPortsV1 = portsV1): readonly string[] {
  if (!Number.isSafeInteger(now) || now < 0) throw Error("Actual restart hold observation time required");
  return Object.freeze(ports.ids(root).filter(id => ports.held(root, id, now)));
}

/** 🔒️ Refuses destructive child retirement under its actual exclusive mounted writer. */
export function requireNoCompilerRestartHoldsV1(imageRoot: string): void {
  const root = unitCacheRootV1(imageRoot), rootStat = lstatSync(root, { throwIfNoEntry: false });
  if (!rootStat) return;
  if (!rootStat.isDirectory() || rootStat.isSymbolicLink()) throw Error("Actual compiler unit cache required");
  const lanes = dirname(lanePathsV1(root, "a").base), stat = lstatSync(lanes, { throwIfNoEntry: false });
  if (!stat) return;
  if (!stat.isDirectory() || stat.isSymbolicLink()) throw Error("Actual compiler lane directory required");
  const names = readdirSync(lanes).filter(name => /^[a-z0-9]{1,12}$/u.test(name)).sort(), ids = laneIdsV1(root);
  if (names.join("/") !== ids.join("/")) throw Error("Complete compiler lane inventory required");
  for (const id of ids) {
    const paths = lanePathsV1(root, id), lane = lstatSync(paths.base), metadata = lstatSync(paths.metadata, { throwIfNoEntry: false });
    if (!lane.isDirectory() || lane.isSymbolicLink()) throw Error("Actual compiler lane required");
    if (!metadata) continue;
    if (!metadata.isFile() || metadata.isSymbolicLink()) throw Error("Actual compiler lane metadata required");
    const record = readLaneV1(root, id);
    if (!record || record.id !== id || record.holdUntilMs !== undefined && (!Number.isSafeInteger(record.holdUntilMs) || record.holdUntilMs < 0)) throw Error("Readable compiler lane restart promise required");
  }
  const held = heldCompilerRestartLanesV1(root, Date.now());
  if (held.length) throw Error("Compiler child retained for lane restart: " + held.join(", "));
}
