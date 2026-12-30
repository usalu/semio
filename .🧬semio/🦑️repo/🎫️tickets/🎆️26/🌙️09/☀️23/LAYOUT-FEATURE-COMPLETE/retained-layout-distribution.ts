/** 🎛️ Builds the held Layout host through the owned overlay and prepared session APIs. */
import assert from "node:assert/strict";
import { createHash, randomBytes } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

type Invocation = import("../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts").ScriptInvocation;
const ticket = dirname(fileURLToPath(import.meta.url));
const devRoot = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev";
const libraryRoot = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const processPackages = "🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript";
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");

export async function buildRetainedLayoutV1(workspace: string, invocation: Invocation, sourceCut: string, environment: NodeJS.ProcessEnv, guestCut?: string): Promise<void> {
  const os = dirname(join(workspace, devRoot));
  const library = join(workspace, libraryRoot);
  const dev = join(workspace, devRoot);
  const [cutApi, sessionApi, contributionApi, engines, linkage, compilerApi, storage, controlApi, artifactApi, activation, schema] = await Promise.all([
    import(join(library, "🎛️commands/🛠️dev/📸️cut/🟦️.ts")),
    import(join(os, "🔌️plugin/📇️registry/🎮️playground/🧭️session/👓️reading/🟦️.ts")),
    import(join(dev, "🧩️contribution/📥️loading/🟦️.ts")),
    import(join(dev, "🚚️distribution/🧩️engines/🟦️.ts")),
    import(join(dev, "🚚️distribution/🔗️linkage/🟦️.ts")),
    import(join(library, "📦️packages/🟦️typescript/🎮️playground/🟦️.ts")),
    import(join(library, "📦️packages/🟦️typescript/💾️storage/🟦️.ts")),
    import(join(workspace, processPackages, "🏗️build/🎟️capacity/🟦️.ts")),
    import(join(library, "📦️packages/🟦️typescript/📦️artifacts/🟦️.ts")),
    import(join(dev, "📦️packages/🟦️typescript/♻️activation/🟦️.ts")),
    import(join(os, "🔌️plugin/📇️registry/🎮️playground/🧭️session/🧬️schema/🔣️.json"), { with: { type: "json" } }),
  ]);
  const authority = artifactApi.readNativeCallerAuthorityV1(invocation.capabilities);
  assert.ok(authority.originalRoot === workspace && authority.repositoryRoot === workspace &&
    authority.sourceRoot === workspace && authority.original.buildMode === "release", "Retained Layout requires the live release Original");
  const selection = ["layout", "react", "release", "--vite-runtime=node", `--source-cut=${sourceCut}`];
  await cutApi.withRetainedSourceCutPreparationOverlayV1(workspace, invocation, selection, sourceCut, async (_cut, overlay, control) => {
    console.log(`Prepared retained Layout overlay ${sourceCut}`);
    let native: { nativeRun: string; guestCut: string; guestReceipt: string } | undefined;
    if (guestCut) {
      const { enterScriptProcessWaitV1 } = await import(join(workspace, "🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts"));
      const marker = join(ticket, "🗑️generated", `layout-session-${guestCut.slice(0, 12)}.json`);
      const leaveWait = enterScriptProcessWaitV1();
      const waitStarted = performance.now();
      let nextReport = waitStarted + 60_000;
      try {
        while (true) {
          const contents = await readFile(marker, "utf8").catch(error => {
            if (error.code === "ENOENT") return undefined;
            throw error;
          });
          if (contents !== undefined) {
            const proof = JSON.parse(contents);
            const { nativeRun } = proof;
            assert.ok(/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(nativeRun ?? ""), "Expected an approved native Layout run");
            const ledger = join(workspace, ".cache/f/runs", nativeRun);
            const run = JSON.parse(await readFile(join(ledger, "run.json"), "utf8"));
            const log = await readFile(join(ledger, "output.log"), "utf8");
            const receipt = await readFile(join(workspace, ".cache/b/p/m/browser/release/modules/📏️layout/🧾️receipt.json"));
            assert.ok(run.id === nativeRun && run.command.includes("stage-layout-catalog.ts publish-layout-release-component") &&
              run.state === "finished" && run.exitCode === 0 && log.split("\n").some(line =>
                line.startsWith("[snapshot] source root ") && line.endsWith(" digest " + guestCut)), "Expected a successful release of the exact native cut");
            assert.deepEqual(proof, { nativeRun, sourceCut, guestCut, guestReceipt: sha(receipt) });
            native = { nativeRun, guestCut, guestReceipt: sha(receipt) };
            break;
          }
          const now = performance.now();
          if (now >= nextReport) {
            console.log(JSON.stringify({ awaitingLayoutGuest: guestCut, seconds: Math.floor((now - waitStarted) / 1000) }));
            nextReport = now + 60_000;
          }
          await delay(5000, undefined, { signal: control.signal });
        }
      } finally {
        leaveWait();
      }
    }
    const files = schema.default.definitions.Protocol.const.files;
    const publicationFiles = [".semio-artifact.json", ...files].sort();
    const path = join(activation.playgroundSessionsRootV1(workspace, "release"), "layout");
    const request = Object.freeze({
      version: 1 as const, path, owner: "playground-session:layout", maximumFiles: files.length,
      maximumBytes: (files.length + 1) * artifactApi.artifactsStorageSchema.definitions.Protocol.const.maximumManifestBytes,
    });
    const session = await sessionApi.withPlaygroundSessionV1(workspace, invocation, "layout", async (_session, projection, sessionControl) => {
      const digests = await Promise.all(publicationFiles.map(async file => [file, sha(await readFile(join(path, file), { signal: sessionControl.signal }))] as const));
      return { projection, digests };
    });
    const playground = session.projection.playgrounds.find(row => row.variant === "layout");
    assert.ok(playground, "The prepared session must contain Layout");
    const contribution = contributionApi.loadDevContribution(overlay.root, playground);
    assert.ok(contribution?.site && contribution.browserEntry, "Layout must declare its browser entry and site");
    const ownFile = path => contributionApi.resolveDevContributionFile(overlay.root, path, contribution.ownerRoot);
    const site = JSON.parse(await readFile(ownFile(contribution.site), "utf8"));
    const root = join(overlay.root, devRoot);
    const { modules, problems } = await linkage.linkDistributionEntry({
      workspace: overlay.root, entry: ownFile(contribution.browserEntry), rendererRoot: root, renderer: "react",
      signal: control.signal, progress: count => { if (count % 500 === 0) console.log(`Linking ${count} modules`); },
    });
    if (problems.length) throw Error(`The Layout entry does not link (\n${problems.join("\n")})`);
    console.log(`Linked ${modules} retained Layout modules`);
    const source = cutApi.playgroundChildEnvironmentV1({ SEMIO_PLUGIN_CATALOG: request.path }, overlay.root, workspace);
    const settings = engines.siteEngineEnvironmentV1(site, environment, contribution.engines);
    const { path: output, inventory } = await compilerApi.buildViteArtifactWithInventoryV1({
      control: controlApi.scriptCompilerAdmissionControlV1(invocation, "vite:entry", 0), invocation,
      mode: "release", root, workspace, runtime: "node", configLoader: "native", signal: control.signal,
      config: ownFile(contribution.viteConfig), owner: "os-dev:layout:react",
      artifactInputs: [
        ...engines.distributionArtifactInputsV1(storage.repositoryCachePartitionRootV1(workspace, "products"), "release", settings, contribution.browserSessionFactories ?? []),
        request,
      ],
      artifactInputScope: (group, build) => artifactApi.withRepositoryArtifactGroupTaskV1(group, invocation, async artifact => {
        const member = artifact.artifacts.find(row => row.path === request.path);
        assert.deepEqual(Object.entries(member?.fileDigests ?? {}).sort(), session.digests, "Layout session bytes changed before Vite acquired them");
        return build();
      }),
      environment: {
        ...source, ...compilerApi.frameworkOsLockedPrefsEnv({ ...settings, SEMIO_BRAND: undefined }),
        SEMIO_SITE_ENGINES: settings.SEMIO_SITE_ENGINES, SEMIO_PLUGIN: "layout", SEMIO_RENDERER: "react",
        SEMIO_BUILD_MODE: "release", SEMIO_BRAND: undefined, SEMIO_STATIC_SITE: "1",
        SEMIO_LOCAL_SITE: undefined, PLAYGROUND_APP_KIND: undefined,
      },
    });
    const folder = join(ticket, "🗑️generated");
    const basename = "vite-" + randomBytes(6).toString("hex") + ".json";
    const sessionRows = [...session.digests].sort(([left], [right]) => left < right ? -1 : left > right ? 1 : 0);
    const proof = JSON.stringify({ version: 1, sourceCut, native: native ?? null, session: sha(Buffer.from(JSON.stringify(sessionRows))), inventory }) + "\n";
    await mkdir(folder, { recursive: true });
    await writeFile(join(folder, basename), proof, { flag: "wx", signal: control.signal });
    console.log(JSON.stringify({ retainedHostInventory: basename, sha256: sha(Buffer.from(proof)), sourceCut }));
    console.log(`Retained distribution ${sourceCut}: ${output}`);
  });
}
