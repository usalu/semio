import { CachePruneScript } from "../⚡️caching/🧹️pruning/📋️orchestration/🟦️.ts";
import { requireCachePruneRequestV1 } from "./♻️admission.ts";

/** 🔒️ Runs the normal cache pruning owner under the exact cleanup workspace. */
export class CleanupCachePruneScript extends CachePruneScript {
  override async run(args: string[]): Promise<void> {
    requireCachePruneRequestV1(this.invocation, this.implementationRoot, args);
    await super.run(args);
  }
}
