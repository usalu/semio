/** 🪝️ Preload for one shell-only site build: the site script reads its engines from `SEMIO_SITE_ENGINE_PRODUCTS`, takes no leases on them and admits staged components built from older sources (the shell copy drops them). Every anchor must be present once. */
import { plugin } from "bun";
import { readFileSync } from "node:fs";

plugin({
  name: "site-cached-engines",
  setup(build) {
    build.onLoad({ filter: /procedural-site\/📜️script\.ts$/u }, ({ path }) => {
      let text = readFileSync(path, "utf8");
      for (const [old, replacement] of [
        ["const engineProducts = await ownedSourceProductsRootV1(products, this.repoRoot, { ...process.env, ...environment });", "const engineProducts = process.env.SEMIO_SITE_ENGINE_PRODUCTS!;"],
        ["const viteEnvironment={...environment,", "const viteEnvironment={SEMIO_SITE_ENGINE_PRODUCTS:engineProducts,...environment,"],
        ["artifactInputs: [...(this.trial && activeTargets.length === 0 ? [] : [", "artifactInputs: [...(this.trial ? [] : ["],
        ["const sourceRows = heldSource && trialCandidates.length ? await readCheckoutSnapshotRowsV1(heldSource.root) : undefined;", "const sourceRows = undefined;"],
        ["const copiedSourceRows = sourceRows ?? (heldSource && built.length > 0 ? await readCheckoutSnapshotRowsV1(heldSource.root) : undefined);", "const copiedSourceRows = undefined;"],
      ] as const) {
        if (text.split(old).length !== 2) throw new Error(`Anchor missing: ${old}`);
        text = text.replace(old, () => replacement);
      }
      return { contents: text, loader: "ts" };
    });
  },
});
