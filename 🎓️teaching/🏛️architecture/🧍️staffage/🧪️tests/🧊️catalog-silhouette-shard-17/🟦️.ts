/** 🧩️ Shard 17 of the catalog silhouette sweep.
 *
 * @see ../🧊️catalog-silhouette/🟦️.ts — the sweep, the findings and the dealing of the assets into shards
 */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { shardScenarios } from "../🧊️catalog-silhouette/🟦️.ts";

export default defineTestAdapter({ implementation: "typescript", scenarios: shardScenarios(16) });
