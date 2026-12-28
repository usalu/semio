import rendererEntries from "../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🖥️renderer/🔣️entries.json" with { type: "json" };

/** 🎯 Uses the declared Vite configuration and browser entry for a release with no session factories. */
export function playgroundReleaseSourceScopeV1(contribution, rendererRoot) {
  const inputs = ["viteBundleSources"];
  if (contribution?.browserSessionFactories?.length !== 0 || !contribution.viteConfig || !contribution.browserEntry) {
    return { inputs, metadata: { semio: { orchestrator: true } } };
  }
  const runtimeSourceEntries = [contribution.releaseViteConfig ?? contribution.viteConfig, contribution.browserEntry, ...(rendererRoot === undefined ? [] : [`${rendererRoot}/${rendererEntries.react}`])].map((path) => "{workspaceRoot}/" + path);
  return { inputs, metadata: { semio: { sourceInputObservation: "freshness", runtimeSourceEntries } } };
}
