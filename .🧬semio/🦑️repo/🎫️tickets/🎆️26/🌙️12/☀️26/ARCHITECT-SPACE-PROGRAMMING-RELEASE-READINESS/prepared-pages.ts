import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { lstat, readFile, readdir } from "node:fs/promises";
import { isAbsolute, join, relative, resolve, sep } from "node:path";
import { readPlayPageCohortV1, requirePlayPageCohortDigestV1, requirePlayPageCohortMemberV1 } from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/📦️site/📄pages/📦️publication/📋️contract/🟦️.ts";
import publication from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/📦️site/📄pages/📦️publication/🧬️schema/🔣️.json" with { type: "json" };

const { cohort: cohortFile, manifest: manifestFile } = publication.definitions.Protocol.const;
const preparation = "repo tools exec --light repo -- ./📜️script.ts site programming prepare ";

/** 🧾️ Reads one native Programming export identity from its finished repository run. */
export function preparedProgrammingCohortV1(command: string, output: string, generated: string): { directory: string; cohort: string } {
  const versions = [...output.matchAll(/^Play standalone verified cohort ([a-f0-9]{64})\s*$/gmu)];
  const exports = [...output.matchAll(/^Play export complete: 1 families in ([^\r\n]+); rules in ([^\r\n]+)$/gmu)];
  const directory = exports[0]?.[1], rules = exports[0]?.[2];
  const owned = command.replace(/^repo capacity run --memory=[1-9]\d* --cpu=[1-9]\d* --jobs=1 -- /u, "");
  const authoredCommand = preparation + directory;
  const matchesCommand = authoredCommand.startsWith(owned) || owned === authoredCommand + " --small-heap";
  if (!directory || !isAbsolute(directory) || versions.length !== 1 || exports.length !== 1 ||
      !owned.startsWith(preparation) || owned.length === preparation.length || !matchesCommand ||
      rules !== join(directory, "🔣️cdn.json")) throw Error("Exact Programming preparation receipt required.");
  const child = relative(generated, directory);
  if (!child || child === ".." || child.startsWith(".." + sep) || isAbsolute(child) || resolve(directory) !== directory) {
    throw Error("The Programming export must belong to this ticket's generated directory.");
  }
  return { directory, cohort: versions[0]![1]! };
}

async function evidence(path: string): Promise<Buffer> {
  const info = await lstat(path);
  if (!info.isFile() || info.size <= 0 || info.size > 64 * 1024 * 1024) throw Error("Invalid Programming cohort evidence.");
  return readFile(path);
}

/** 🔐️ Verifies every exported file against the prepared cohort before staged installation. */
export async function verifyPreparedProgrammingPageV1(directory: string, expected: string, signal?: AbortSignal): Promise<string> {
  const bytes = await evidence(join(directory, cohortFile));
  requirePlayPageCohortDigestV1(bytes, expected);
  const cohort = readPlayPageCohortV1(JSON.parse(bytes.toString("utf8")), "release");
  if (cohort.pages.length !== 1) throw Error("Standalone Programming must export exactly one page.");
  const source = join(directory, "play");
  if (!(await lstat(directory)).isDirectory() || !(await lstat(source)).isDirectory()) throw Error("Physical Programming export required.");
  const manifest = requirePlayPageCohortMemberV1(cohort, "play", await evidence(join(source, manifestFile)), "release");
  const files = new Map(manifest.files.map(row => [row.path, row]));
  async function visit(root: string, prefix: string): Promise<void> {
    for (const entry of await readdir(root, { withFileTypes: true })) {
      signal?.throwIfAborted();
      const name = prefix + entry.name, path = join(root, entry.name);
      if (entry.isDirectory()) { await visit(path, name + "/"); continue; }
      if (entry.isFile() && name === manifestFile) continue;
      const expected = files.get(name);
      if (!entry.isFile() || !expected || (await lstat(path)).size !== expected.bytes) throw Error("Unexpected Programming export file: " + name);
      const hash = createHash("sha256");
      for await (const chunk of createReadStream(path, { signal })) hash.update(chunk);
      if (hash.digest("hex") !== expected.sha256) throw Error("Changed Programming export file: " + name);
      files.delete(name);
    }
  }
  await visit(source, "");
  if (files.size) throw Error("Programming export is missing: " + files.keys().next().value);
  return source;
}
