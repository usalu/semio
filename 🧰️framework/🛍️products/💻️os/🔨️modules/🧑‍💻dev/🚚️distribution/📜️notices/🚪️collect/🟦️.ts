import { preflightClosureV1, preflightPortsV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🚦️preflight/🟦️.ts";
import { preparedRendererRowsV1 } from "../../../🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/📋️contract/🟦️.ts";
import { releaseNoticesV1, type NoticesV1 } from "../🟦️.ts";

/** 🚪️ The notices of one site of this checkout: its components, its engines and the pages of its variant. */
export async function collectReleaseNoticesV1(workspace: string, output: string, variant: string, declared: readonly string[]): Promise<NoticesV1> {
  const request = { variant, renderer: "react", profile: "release" as const };
  const components = [...declared, ...preparedRendererRowsV1(variant).map(row => row.manifest)];
  const pages = (await preflightPortsV1.pages(workspace, request)).map(row => row.entry);
  return releaseNoticesV1(workspace, output, preflightClosureV1, components, pages);
}
