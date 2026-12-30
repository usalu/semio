import { constants } from "node:fs";
import { lstat, mkdir, mkdtemp, open, realpath, rm, writeFile } from "node:fs/promises";
import { basename, join, resolve, sep } from "node:path";
import type { ComponentModelV1 } from "../👓️reading/🟦️.ts";
import schema from "./🔣️.json" with {type:"json"};

const policy = schema.definitions.Layout.const;
type HeldModel = Pick<ComponentModelV1, "root" | "files" | "recheck"> & {control: Pick<ComponentModelV1["control"],"signal">};
type ExportResult = Readonly<{directory: string; generation: string}>;

/** 📤️ Exports the leased model and complete direct file roster into a new private directory. */
export async function exportHeldModelV1(parent: string, read: (body: (model: HeldModel) => Promise<ExportResult>) => Promise<ExportResult>): Promise<ExportResult> {
  const submitted = resolve(parent), physical = await realpath(submitted);
  if (physical.normalize("NFC") !== submitted.normalize("NFC") || !(await lstat(submitted)).isDirectory()) {
    throw Error("An existing physical component export parent is required");
  }
  let directory: string | undefined;
  try {
    return await read(async model => {
      const {signal} = model.control;
      signal.throwIfAborted();
      await model.recheck();
      const generation = basename(model.root);
      if (!new RegExp(schema.properties.generation.pattern, "u").test(generation) ||
          model.files.some(name => name === "." || name === ".." || !name || /[\\/:]/u.test(name))) {
        throw Error("Canonical component generation and direct file roster required");
      }
      if (physical === model.root || physical.startsWith(model.root + sep)) {
        throw Error("Choose an export parent outside the leased model");
      }
      const longest = join(physical, policy.directoryPrefix + "000000");
      if ([join(longest, policy.head), ...model.files.map(name => join(longest, generation, name))]
          .some(path => path.length > policy.maximumPathUnits)) throw Error("Component export exceeds the publication path limit");
      directory = await mkdtemp(join(physical, policy.directoryPrefix));
      const output = join(directory, generation);
      await mkdir(output, {mode:0o700});
      const buffer = Buffer.allocUnsafe(1024 * 1024);
      for (const name of model.files) {
        signal.throwIfAborted();
        const source = join(model.root, name);
        if (!(await lstat(source)).isFile()) throw Error("Expected a direct regular component model file");
        const input = await open(source, constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0));
        try {
          const destination = await open(join(output, name), "wx", 0o600);
          try {
            let position = 0;
            const size = (await input.stat()).size;
            while (position < size) {
              signal.throwIfAborted();
              const {bytesRead} = await input.read(buffer, 0, Math.min(buffer.length, size - position), position);
              if (!bytesRead) throw Error("Component model file ended during export");
              let written = 0;
              while (written < bytesRead) {
                const {bytesWritten} = await destination.write(buffer, written, bytesRead - written, position + written);
                if (!bytesWritten) throw Error("Component model export made no write progress");
                written += bytesWritten;
              }
              position += bytesRead;
            }
            if ((await input.stat()).size !== size) throw Error("Component model file changed during export");
          } finally { await destination.close(); }
        } finally { await input.close(); }
      }
      await model.recheck();
      await writeFile(join(directory, policy.head), JSON.stringify({version:1, generation, previous:[]}) + "\n", {flag:"wx",mode:0o600,signal});
      return {directory, generation};
    });
  } catch (error) {
    if (directory) await rm(directory, {recursive:true,force:true});
    throw error;
  }
}
