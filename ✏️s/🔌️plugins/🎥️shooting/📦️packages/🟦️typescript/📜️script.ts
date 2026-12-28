#!/usr/bin/env repo
import { receiveScriptProcessInvocation } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
/** 🗜️ shooting TypeScript package */
import { join } from "node:path";
import { runCmd } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { BundleScript, ScriptRouter } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runScriptMain } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
class TestScript extends BundleScript {
  run(): void {
    const subset = join(this.repoRoot, "✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any");
    runCmd(process.execPath, [
      "test",
      join(this.repoRoot, "✏️s/🧑‍💻dev/🧩️catalog/🧪️tests/🎥️shooting-route/🔬️unit/🟦️.ts"),
      join(this.repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🧪️export/🟦️.ts"),
      join(this.repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🧪️tests/📬️delivery/notice.test.ts"),
      join(this.repoRoot, "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🖼️icon-transform/🟦️.ts"),
      join(subset, "🧬️schema/🧪️tests/🛂️parsing/🟦️.ts"),
      join(subset, "🧬️schema/🧪️tests/☀️sun/🟦️.ts"),
      join(subset, "✏️editor/🧪️tests/📷️shot-camera/🟦️.ts"),
      join(subset, "✏️editor/🧪️tests/🧭️standard-views/🟦️.ts"),
      join(subset, "✏️editor/🧪️tests/📡️model-sync-size/🟦️.ts"),
      join(subset, "✏️editor/🧪️tests/🖨️export-file-names/🟦️.ts"),
      join(subset, "📚️examples/🎬️demo/🧪️tests/🧩️example/🟦️.ts"),
      join(subset, "📚️examples/🌲️hexagonal-cut-concrete-forest-left/🧪️tests/🧩️example/🟦️.ts"),
      join(this.repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🧪️tests/🕶️line-visibility/🟦️.ts"),
      join(subset, "🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts"),
      join(subset, "✏️editor/📚️examples/🎬️demo-session/🧪️tests/🧩️example/🟦️.ts"),
      join(this.repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🧪️tests/🖋️clean-drawing/🟦️.ts"),
      join(this.repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🧪️tests/📏️sheet/🟦️.ts"),
      join(this.repoRoot, "✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🎬️shot-commands/🟦️.ts"),
      join(this.repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🧪️tests/✂️surface-intersections/🟦️.ts"),
      join(this.repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🧪️tests/🕸️mesh-topology/🟦️.ts"),
      join(this.repoRoot, "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🧪️tests/🗺️fill-regions/🟦️.ts"),
      join(this.repoRoot, "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🧪️tests/🧹️line-cleanup/🟦️.ts"),
      join(this.repoRoot, "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🧪️tests/🪞️reflected-ranges/🟦️.ts"),
      join(this.repoRoot, "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🏷️source-layer/🧪️tests/🟦️.test.ts"),
      join(this.repoRoot, "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🎨️texture-mean/🧪️tests/🟦️.test.ts"),
      join(this.repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🧪️tests/🔪️section-drawing/🟦️.ts"),
      join(this.repoRoot, "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/✂️section-cut/🧪️tests/🟦️.test.ts"),
      join(subset, "✏️editor/🎮️commands/📷️shot/🧪️tests/🔪️section-presets/🟦️.ts"),
    ]);
  }
}
const router = new ScriptRouter(import.meta.dir).register("test", TestScript);
await receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original, ...({ defaultCommand: "test" }) }));
