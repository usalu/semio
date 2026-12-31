/** 🏷️ Asks the repo's own rule whether the mutation folders the taxonomy names keep their emoji identities; one broken name stops the plug-in catalogue on every machine while every compile passes (glTF's `omitted-glb`, 31 December). Without an argument it judges live, with the name of a stage the stage's taxonomy over live's, and prints only what live does not already have. About 0.1 s, reads two files.
 * usage: bun taxonomy-rule.ts [stage name]   Exit 0: nothing (new), 1: named problems, 2: could not judge.
 * @see ../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/👥️mutation-owner-rules/🟦️.ts */
import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { join, resolve } from "node:path";
const root = resolve(import.meta.dir, "../../../../../../.."), library = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/", file = library + "🔣️taxonomy.json", stage = process.argv[2];
try {
  const { mutationDomainOwnersProblems } = await import(join(root, library, "🔍️discovery/👥️mutation-owner-rules/🟦️.ts"));
  const judge = async (path: string): Promise<string[]> => { const taxonomy = await Bun.file(path).json(); return mutationDomainOwnersProblems(taxonomy.mutationDomainOwners, taxonomy.pathEmojiPolicy.genericEmojiIdentities); };
  const live = await judge(join(root, file)), staged = stage ? join(homedir(), ".local/share/semio", stage, "tree", file) : undefined;
  const found = staged === undefined ? live : existsSync(staged) ? (await judge(staged)).filter((problem) => !live.includes(problem)) : [];
  if (stage && staged && existsSync(staged)) { const after = await judge(staged); for (const problem of live.filter((row) => !after.includes(row))) console.log("MENDED " + problem); }
  for (const problem of found) console.log("BROKEN " + problem);
  process.exit(found.length ? 1 : 0);
} catch (error) { console.error(String(error)); process.exit(2); }
