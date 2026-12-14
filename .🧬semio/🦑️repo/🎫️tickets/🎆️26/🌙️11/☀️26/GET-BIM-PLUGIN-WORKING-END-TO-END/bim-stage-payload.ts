import { existsSync, lstatSync } from "node:fs";
import { join } from "node:path";

export function flatStage(directory: string): boolean {
  const objects = lstatSync(join(directory, "objects"), {throwIfNoEntry: false});
  if (!objects) return false;
  if (!objects.isDirectory() || existsSync(join(directory, "tree"))) throw Error("Ambiguous stage payload: " + directory);
  return true;
}

export function stagePayload(directory: string, file: string, digest: string): string {
  if (!/^[a-f0-9]{64}$/.test(digest)) throw Error("Malformed stage payload digest");
  return flatStage(directory) ? join(directory, "objects", digest) : join(directory, "tree", file);
}
