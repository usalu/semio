import { lstatSync, readFileSync, readdirSync } from "node:fs";
import { basename, dirname } from "node:path";
import { actorTypegenTarget } from "../📋️plan/🟦️.ts";
import { renderActorTypegenV1 } from "../🖨️render/🟦️.ts";

/** ✅️ Compares the complete generated actor mirror with the owner-rendered schema bytes. */
export function verifyActorTypegenV1(root: string): boolean {
  const target = actorTypegenTarget(root);
  const directory = dirname(target);
  if (!lstatSync(directory).isDirectory() || !lstatSync(target).isFile()) return false;
  const entries = readdirSync(directory);
  return entries.length === 1 && entries[0] === basename(target)
    && readFileSync(target).equals(Buffer.from(renderActorTypegenV1()));
}

if (import.meta.main) process.exitCode = verifyActorTypegenV1(process.cwd()) ? 0 : 1;
