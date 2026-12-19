import{fileURLToPath}from"node:url";
import{relative}from"node:path";

/** 🔑️ Names a kernel entry by its path below the repository root that owns this module, so the door that pins it and the command that looks it up agree whether the command runs on the live tree or on a snapshot of it. A leaf: the sealed front door keys its group entries with it and must not reach the selection of commands.
 * @see ../🟦️.ts the selection that re-exports it */
export function repositoryCommandKernelKeyV1(entry: string): string {
 return relative(fileURLToPath(new URL("../".repeat(9), import.meta.url)), entry).split("\\").join("/");
}
