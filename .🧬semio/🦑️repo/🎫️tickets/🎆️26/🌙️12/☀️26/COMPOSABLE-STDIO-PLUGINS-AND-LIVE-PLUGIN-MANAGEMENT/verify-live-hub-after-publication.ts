import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { matchesStdioDescriptorReceiptV1 } from "./descriptor-launch-observation";
import { buildNativeMountedRendererTest } from "./native-renderer-cargo-output";
import roster from "../../../../../../../🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🔣️.json" with { type: "json" };
import threeDimensional from "./plugin-3d-group.json" with { type: "json" };

const workspace = new URL("../../../../../../../", import.meta.url);
const followOnName = process.argv.find(arg => arg.startsWith("--follow-on-log="))?.slice("--follow-on-log=".length) ?? "follow-on-descriptor-publication.log";
assert.match(followOnName, /^follow-on-descriptor-(?:publication|recovery|ordered|retry)\.log$/u);
const followOnLog = new URL("🗑️generated/" + followOnName, import.meta.url);
const prerequisiteRuns = [
  knownRun("--standard-run=", "20261226T231642391Z-87753-38zri4"),
  knownRun("--registry-run=", "20261227T031301704Z-69712-l31ebc"),
];
const publishedMarkers = ["Verified the published 3D group", "Verified the published video tag"];
const composition = "@semio-tech/s-dev-composition";
const liveCheck = "os-hub:live-trusted-catalog-check";

function knownRun(option: string, initial: string): string {
  const id = process.argv.find(arg => arg.startsWith(option))?.slice(option.length) ?? initial;
  assert.match(id, /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);
  return id;
}

async function publicationReady() {
  const runs = await Promise.all(prerequisiteRuns.map(async (id, index) => {
    const path = new URL(".cache/f/runs/" + id + "/run.json", workspace);
    const run = JSON.parse(await readFile(path, "utf8")) as { id: string; command: string; state: string; exitCode?: number };
    assert.equal(run.id, id);
    if (index === 0) {
      assert(matchesStdioDescriptorReceiptV1(run.command), "Stdio descriptor receipt does not match the authored roster");
      if (run.state !== "running") assert.equal(run.exitCode, 0, id + " descriptor publication failed");
    } else {
      assert(run.command.includes(composition + ":generate"), id + " is not the earlier registry producer");
      assert(["running", "finished", "failed"].includes(run.state));
    }
    return run;
  }));
  const followOn = await readFile(followOnLog, "utf8");
  const descriptorsReady = publishedMarkers.every(marker => followOn.includes(marker));
  if (!descriptorsReady && /AssertionError|Stdio publication (?:failed|did not finish)|repo components failed/u.test(followOn)) {
    throw new Error("The dependent descriptor publication or validation failed");
  }
  return { runs, descriptorsReady };
}

async function runTarget(target: string, args: readonly string[] = []): Promise<void> {
  const child = Bun.spawn(["repo", "run", target, "--language=en", ...(args.length ? ["--", ...args] : [])], { cwd: fileURLToPath(workspace), stdout: "inherit", stderr: "inherit" });
  assert.equal(await child.exited, 0, target + " failed");
}

let state = await publicationReady();
console.log(state.runs.map(run => run.id + " " + run.state).join("\n"));
console.log(state.descriptorsReady ? "Published 3D and video checks passed" : "Waiting for published 3D and video checks");
console.log("After the descriptor checks and earlier producer settle: generate, check-generated, selected descriptors, live Hub and mounted Play");
if (!process.argv.includes("--check-plan")) {
  while (!state.descriptorsReady || state.runs.some(run => run.state === "running")) {
    await Bun.sleep(30_000);
    state = await publicationReady();
  }
  await runTarget(composition + ":generate");
  await runTarget(composition + ":check-generated");
  const { publishedCatalogProjectionRootV1, readGeneratedCatalogProjection } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts");
  const catalogRoot = publishedCatalogProjectionRootV1(fileURLToPath(workspace), {});
  assert(catalogRoot, "The canonical plugin catalog publication must supply its output root");
  const projection = readGeneratedCatalogProjection(catalogRoot);
  assert.equal(projection.playgrounds.find(row => row.variant === "s")?.pluginId, "space", "The mounted Play root must have a current host descriptor");
  const tags = new Map(projection.entries.map(entry => [entry.pluginId, new Set(entry.tags)]));
  const owners = [
    ...roster.owners.map(owner => ({ id: owner.id, tags: owner.tags })),
    ...threeDimensional.owners.map(owner => ({ id: owner.id, tags: [threeDimensional.tag] })),
    { id: "animate", tags: ["video"] },
  ];
  for (const owner of owners) for (const tag of owner.tags) {
    assert(tags.get(owner.id)?.has(tag), owner.id + " lacks its published runtime tag " + tag);
  }
  console.log("Verified " + owners.length + " authored tag owners in one runtime catalog publication");
  const { trustedBootstrapPreflightDescriptorsV1, trustedBootstrapSelectPackages } = await import("../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts");
  const { LIVE_STDIO_CATALOG_SELECTIONS } = await import("../../../../../../../🌎️hub/🧪️tests/🔄️catalog-live/🟦️.ts");
  for (const list of LIVE_STDIO_CATALOG_SELECTIONS) {
    trustedBootstrapPreflightDescriptorsV1(fileURLToPath(workspace), trustedBootstrapSelectPackages(list));
  }
  const macChrome = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
  const browser = process.env.SEMIO_PLUGIN_GROUP_BROWSER ?? (process.platform === "darwin" && await Bun.file(macChrome).exists() ? macChrome : undefined);
  console.log("Starting the native Hub rotation and both mounted Play checks");
  await runTarget(liveCheck, ["--mounted-play", ...(browser ? ["--browser-executable=" + browser] : [])]);
  console.log("Building the retained native renderer test executable");
  const executable = await buildNativeMountedRendererTest(fileURLToPath(workspace));
  await runTarget(liveCheck, ["--mounted-native", executable]);
}
