import { lstatSync, readFileSync } from "node:fs";
import { dirname, isAbsolute, join, parse, relative, resolve, sep } from "node:path";
import { refuseProcessV1 } from "../../📖️texts/🟦️.ts";

/** 🔎️ Limits paired workspace-marker discovery to one caller-owned ancestry. */
export interface WorkspaceRootSearch {
  readonly stopAt?: string;
}

/** 📁️ Resolves the nearest declared package workspace with build authority and refuses missing or escaping roots. */
export function findWorkspaceRoot(start?: string, options: WorkspaceRootSearch = {}): string {
  let directory = resolve(start?.trim() || process.env.SEMIO_WORKSPACE_ROOT?.trim() || process.env.REPO_ROOT?.trim() || process.cwd());
  const boundary = resolve(options.stopAt ?? parse(directory).root), distance = relative(boundary, directory);
  if (isAbsolute(distance) || distance === ".." || distance.startsWith(`..${sep}`)) throw refuseProcessV1("invalid","routing.workspace-root-boundary-must-contain-its-start");
  for (let depth = 0; depth < 32; depth++) {
    if (["📋️project.json", "package.json"].every((filename) => lstatSync(join(directory, filename), { throwIfNoEntry: false })?.isFile())) {
      const { workspaces } = JSON.parse(readFileSync(join(directory, "package.json"), "utf8"));
      if (Array.isArray(workspaces) || workspaces !== null && typeof workspaces === "object") return directory;
    }
    if (directory === boundary) break;
    const parent = dirname(directory);
    if (parent === directory) break;
    directory = parent;
  }
  throw refuseProcessV1("invalid","routing.workspace-root-with-paired-build-and-package");
}
