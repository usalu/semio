import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { PUBLISHED_CATALOG_TARGETS_V1, pagesOwnedTargetV1 } from "./pages-owned-targets.ts";

const workspace = new URL("../../../../../../../", import.meta.url);

async function targets(path: string) {
 return JSON.parse(await readFile(new URL(path, workspace), "utf8")).targets;
}

test("scoped catalog tasks retain every authored prerequisite in order", async () => {
 const catalog = await targets("✏️s/🧑‍💻dev/📋️project.json");
 const names = PUBLISHED_CATALOG_TARGETS_V1.map(target => target.split(":")[1]);
 expect(names).toEqual(["generate-stdio-format-claims", "generate"]);
 expect(catalog[names[0]!].dependsOn ?? []).toEqual([]);
 expect(catalog[names[1]!].dependsOn).toEqual([names[0]]);
 for (const target of PUBLISHED_CATALOG_TARGETS_V1) {
  expect(pagesOwnedTargetV1(target)).toEqual(["--tool=semio", "run", target, "--exclude-dependencies", "--parallel=1", "--language=en"]);
 }
});

test("scoped standalone publication and export have no authored dependency omission", async () => {
 const play = await targets("🏢️semio-tech/🎡️play/📋️project.json");
 for (const target of ["publish-standalone", "release-export"]) {
  expect(play[target].dependsOn ?? []).toEqual([]);
  expect(pagesOwnedTargetV1("@semio-tech/semio-tech-play:" + target + ":release", ["--output=stream-without-prefixes"])).toContain("--exclude-dependencies");
 }
 expect(pagesOwnedTargetV1("@semio-tech/semio-tech-play:release-export:release", ["--", "--cohort", "verified-cohort"]).slice(-3)).toEqual(["--", "--cohort", "verified-cohort"]);
});
