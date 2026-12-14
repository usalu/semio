/** 🔭️ What assimp (`assimpjs`, a WebAssembly build) finds in an FBX, read in a process of its own: the heap of a WebAssembly instance never shrinks, so a large file would keep its peak in the checking process for good; in its own process the peak ends with the file and a watcher sees it apart from the export. Without Bun (no child that can run this file) the same function runs in-process.
 *
 * @see ../🟦️.ts — `checkFbx`, which turns the facts into findings
 */
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";
import { ResourceFault } from "../../💾️disk/🟦️.ts";

type AssimpNode = { name: string; children?: AssimpNode[] };
type AssimpScene = { rootnode: AssimpNode; meshes?: { bones?: unknown[] }[]; animations?: { duration: number; tickspersecond: number; channels: { positionkeys: [number, number[]][]; rotationkeys: [number, number[]][]; scalingkeys: [number, number[]][] }[] }[] };

/** 🧾️ The facts: the file could not be read at all (`threw`, `failed` with assimp's error code) or was read (`read`). */
export type AssimpRead =
  | { readonly outcome: "threw"; readonly message: string }
  | { readonly outcome: "failed"; readonly code: string }
  | { readonly outcome: "read"; readonly present: number; readonly meshBones: number; readonly animations: number; readonly channels: number | null; readonly durationS: number; readonly finiteKeys: boolean };

/** 🧩️ A fresh assimp instance per call, in this process. */
export async function assimpRead(bytes: Uint8Array, wanted: readonly string[]): Promise<AssimpRead> {
  const native: { delete(): void }[] = [];
  try {
    const module = await (await import(/* @vite-ignore */ "assimpjs" as string) as { default: () => Promise<any> }).default();
    const list = new module.FileList();
    native.push(list);
    list.AddFile("model.fbx", bytes);
    const result = module.ConvertFileList(list, "assjson");
    native.push(result);
    if (!result.IsSuccess()) return { outcome: "failed", code: result.GetErrorCode() };
    const scene = JSON.parse(new TextDecoder().decode(result.GetFile(0).GetContent())) as AssimpScene;
    const names = new Set<string>();
    const walk = (node: AssimpNode): void => {
      names.add(node.name);
      node.children?.forEach(walk);
    };
    walk(scene.rootnode);
    const animation = scene.animations?.[0];
    const keys = animation?.channels.flatMap((c) => [...c.positionkeys, ...c.rotationkeys, ...c.scalingkeys]) ?? [];
    return {
      outcome: "read",
      present: wanted.filter((bone) => names.has(bone)).length,
      meshBones: (scene.meshes ?? []).reduce((n, m) => n + (m.bones?.length ?? 0), 0),
      animations: (scene.animations ?? []).length,
      channels: animation === undefined ? null : animation.channels.length,
      durationS: animation === undefined ? NaN : animation.duration / (animation.tickspersecond || 1),
      finiteKeys: keys.every(([t, v]) => Number.isFinite(t) && v.every(Number.isFinite)),
    };
  } catch (error) {
    return { outcome: "threw", message: (error as Error).message };
  } finally {
    for (const object of native) object.delete();
  }
}

/** 🚀️ The facts of the file, read in a child process (`bun` running this file) when this process is Bun, else in-process; a child that dies or answers nothing is a machine fault (`ResourceFault`), never findings of the file. */
export function assimpIsolated(bytes: Uint8Array, wanted: readonly string[]): Promise<AssimpRead> {
  if (process.versions.bun === undefined) return assimpRead(bytes, wanted);
  return new Promise((resolve, reject) => {
    const child = spawn(process.execPath, [fileURLToPath(import.meta.url), JSON.stringify(wanted)], { stdio: ["pipe", "pipe", "ignore"] });
    const out: Buffer[] = [];
    child.stdout.on("data", (chunk: Buffer) => out.push(chunk));
    child.on("error", (error) => reject(new ResourceFault(`the assimp child process did not start: ${error.message}`)));
    child.on("close", (code) => {
      try {
        resolve(JSON.parse(Buffer.concat(out).toString("utf8")) as AssimpRead);
      } catch {
        reject(new ResourceFault(`the assimp child process ended with code ${code} and no answer (killed, out of memory or out of time): repeat the unit`));
      }
    });
    child.stdin.on("error", () => undefined);
    child.stdin.end(bytes);
  });
}

if (import.meta.main) {
  const chunks: Buffer[] = [];
  for await (const chunk of process.stdin) chunks.push(chunk as Buffer);
  const read = await assimpRead(new Uint8Array(Buffer.concat(chunks)), JSON.parse(process.argv[2]!) as string[]);
  process.stdout.write(JSON.stringify(read));
}
