#!/usr/bin/env repo
/** 📜️ Checks and accepts an assembled Norms site or opens the release commands. */
import { join, resolve } from "node:path";
import { normsSiteResourceV1, requireNormsSiteV1 } from "./🔨️modules/🔍️site-check/🟦️.ts";

const workspace = resolve(import.meta.dirname, "../..");
const output = resolve(workspace, process.env.SEMIO_NORMS_OUTPUT_ROOT ?? ".out/norms");
const published = join(output, process.env.SEMIO_NORMS_SITE ?? "site");

async function run(command: string | undefined, argument: string | undefined): Promise<void> {
  if (command === "check") {
    requireNormsSiteV1(published);
    console.log(`publishable: ${published}`);
    return;
  }
  if (command === "stage-pages") {
    if (!argument || process.argv.length !== 4) throw Error("Usage: stage-pages <absolute-pages-checkout>");
    const [{ repositoryLeaseDirectoryV1 }, { receiveOrOpenScriptProcessInvocationV1, withIssuedResourceControlV1 }, { stageNormsPagesV1 }] = await Promise.all([
      import("../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts"),
      import("../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),
      import("./🔨️modules/🚚️pages/🟦️.ts"),
    ]);
    await receiveOrOpenScriptProcessInvocationV1(process.env,"norms:stage-pages",invocation => withIssuedResourceControlV1(invocation,"norms:stage-pages",0,control => stageNormsPagesV1(published,argument,{leaseDirectory:repositoryLeaseDirectoryV1(workspace),signal:control.signal,progress:path=>console.log(path)})));
    console.log(`Pages checkout staged: ${argument}`);
    return;
  }
  if (command === "accept") {
    if (argument !== undefined && argument !== "en1993") throw Error("Usage: accept [en1993]");
    const [{ repositoryLeaseDirectoryV1 }, { repoPlaywrightBrowsersPath }, { acceptNormsSiteV1, NORMS_BROWSER_MEMORY_MEGABYTES }, { BUILD_HOST_CAPACITY_POLICY_V1, withRootCommandCapacityV1 }, { readLiveHostCapacityReservationV1 }, { receiveOrOpenScriptProcessInvocationV1, withIssuedResourceControlV1 }, { acquireResourceLease }] = await Promise.all([
      import("../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts"),
      import("../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts"),
      import("./🔨️modules/✅️browser-acceptance/🟦️.ts"),
      import("../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts"),
      import("../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts"),
      import("../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),
      import("../../🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts"),
    ]);
    await receiveOrOpenScriptProcessInvocationV1(process.env, "norms:accept", invocation =>
      withIssuedResourceControlV1(invocation, "norms:accept", 0, control =>
        withRootCommandCapacityV1("norms:browser-acceptance", async environment => {
          const reservation = readLiveHostCapacityReservationV1({ ...process.env, ...environment }, BUILD_HOST_CAPACITY_POLICY_V1);
          if ((reservation?.reservedMegabytes ?? 0) < NORMS_BROWSER_MEMORY_MEGABYTES) throw Error("Norms browser acceptance requires its full host memory reservation");
          const lease = await acquireResourceLease({ directory: repositoryLeaseDirectoryV1(workspace), resource: normsSiteResourceV1(published), mode: "shared", signal: control.signal });
          try {
            requireNormsSiteV1(published);
            process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoPlaywrightBrowsersPath(workspace);
            await acceptNormsSiteV1(published, { signal: control.signal, progress: message => console.log(message), selection: argument });
            requireNormsSiteV1(published);
          } finally { lease.release(); }
        }, { signal: control.signal, megabytes: NORMS_BROWSER_MEMORY_MEGABYTES, retainReservation: true })));
    console.log(`Browser acceptance passed: ${published}`);
    return;
  }
  const { runNormsRelease } = await import("./📜️release.ts");
  await runNormsRelease(command, argument, published);
}

/** 📕️ Loads the finite release owner for the registered repository route. */
export async function loadNormsReleaseOwnerV1() { return (await import("./🚪️release-command/👷️owner.ts")).NormsReleaseScriptV1; }

if (import.meta.main) await run(process.argv[2], process.argv[3]);
