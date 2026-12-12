import { lstatSync, readFileSync } from "node:fs";
import { basename, join } from "node:path";

/** 📖️ Reads bounded records and surfaces incomplete slots or exhausted capacity. */
export function readCargoFailuresV1(directory: string): { records: unknown[]; incomplete: string[]; overflow: boolean; availability: "available" | "pending" | "absent" } {
  const run = JSON.parse(readFileSync(join(directory, "run.json"), "utf8"));
  if (run.version !== 1 || run.id !== basename(directory) || typeof run.state !== "string") throw Error("managed run record required");
  const records: unknown[] = [],
    incomplete: string[] = [];
  for (let i = 0; i < 32; i++) {
    const path = join(directory, `cargo-failure-${i}.json`);
    try {
      const stat = lstatSync(path);
      if (!stat.isFile() || stat.isSymbolicLink() || stat.size > 131072) throw Error("invalid extent");
      const value = JSON.parse(readFileSync(path, "utf8"));
      if (
        !value ||
        typeof value !== "object" ||
        Object.keys(value).sort().join(",") !== "clippedStderr,dropped,droppedStderr,exitCode,malformed,owner,records,run,signal,stderr,version" ||
        value.version !== 1 ||
        value.run !== basename(directory) ||
        typeof value.owner !== "string" ||
        value.owner.length > 512 ||
        !(value.exitCode === null || Number.isSafeInteger(value.exitCode)) ||
        !(value.signal === null || typeof value.signal === "string") ||
        !Array.isArray(value.stderr) ||
        value.stderr.length > 128 ||
        value.stderr.some((row: any) => typeof row !== "string" || row.length > 4096) ||
        !Number.isSafeInteger(value.droppedStderr) ||
        value.droppedStderr < 0 ||
        !Number.isSafeInteger(value.clippedStderr) ||
        value.clippedStderr < 0 ||
        !Array.isArray(value.records) ||
        value.records.length > 32 ||
        !Number.isSafeInteger(value.dropped) ||
        value.dropped < 0 ||
        !Number.isSafeInteger(value.malformed) ||
        value.malformed < 0 ||
        value.records.some(
          (row: any) =>
            !row ||
            Object.keys(row).sort().join(",") !== "clipped,message,package,rendered" ||
            typeof row.package !== "string" ||
            row.package.length > 512 ||
            typeof row.message !== "string" ||
            row.message.length > 4096 ||
            typeof row.rendered !== "string" ||
            row.rendered.length > 8192 ||
            typeof row.clipped !== "boolean",
        )
      )
        throw Error("invalid record");
      records.push(value);
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "ENOENT") incomplete.push(path);
    }
  }
  let overflow = false;
  try {
    lstatSync(join(directory, "cargo-failure-overflow"));
    overflow = true;
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
  }
  return { records, incomplete, overflow, availability: records.length ? "available" : run.state === "running" ? "pending" : "absent" };
}

/** 🧾️ Renders retained compiler and stderr evidence without the reclaimed lane. */
export function replayCargoFailuresV1(value: { records: { message: string; rendered: string; clipped: boolean }[]; stderr: string[]; dropped: number; droppedStderr: number; clippedStderr: number }): string {
  return [
    ...value.records.map((row) => row.rendered || row.message),
    ...value.stderr,
    `[cargo-failure-custody] dropped=${value.dropped} clipped-records=${value.records.filter((row) => row.clipped).length} stderr-dropped=${value.droppedStderr} stderr-clipped=${value.clippedStderr}`,
  ].join("\n");
}
