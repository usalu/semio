import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

export async function checkLowpolyLinkage() {
    const workspace = process.cwd();
    const rendererRoot = resolve(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev");
    const contribution = await Bun.file(resolve(workspace, "✏️s/🧑‍💻dev/🎭️variants/💠️lowpoly/🧬️schema/🔣️.json")).json();
    const linkage = await import(pathToFileURL(resolve(rendererRoot, "🚚️distribution/🔗️linkage/🟦️.ts")).href);
    return linkage.linkDistributionEntry({
        workspace,
        entry: resolve(workspace, contribution.browserEntry),
        rendererRoot,
        renderer: "react",
        signal: AbortSignal.timeout(90_000),
        progress: (count: number) => {
            if (count % 500 === 0) console.log("Linked %d modules", count);
        },
    });
}

if (import.meta.main) {
    const result = await checkLowpolyLinkage();
    console.log(JSON.stringify(result, null, 2));
    process.exitCode = Number(result.problems.length > 0);
}
