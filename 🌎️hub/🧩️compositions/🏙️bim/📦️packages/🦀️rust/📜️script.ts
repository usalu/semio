#!/usr/bin/env repo
import { isAbsolute } from "node:path";
import { receiveScriptProcessInvocation, withIssuedResourceControlV1 } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { resolveTestLevel } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
/** 🏙️ `@semio-tech/bim-plugin` router: `repo ./📜️script.ts test`. */
import { runRepositoryCargoTests } from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🦀️cargo/🟦️.ts";
import { BundleScript, ScriptRouter } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { prepareRepositoryBrowserV1 } from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts";
import { verifyBimGuest } from "../../🧪️tests/🌐️guest/🟦️.ts";
import { readBoundedGuestFileV1, readRetainedGuestInputV1, runRetainedBimGuestV1 } from "../../🧪️tests/🌐️guest/👷️node/🟦️.ts";
import { withPlaygroundSessionV1 } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/👓️reading/🟦️.ts";
import { browserProductRootsV1 } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📂️paths/🟦️.ts";
import { runScriptMain } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runRepoScriptMain } from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🏃️process/🟦️.ts";
import { requireBimGuest } from "./🪪️guest-digest.ts";
import {retainedGuestCallerV1} from "../../🧪️tests/🌐️guest/👷️node/caller.ts";

class TestScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    const { rest } = resolveTestLevel(segments);
    const component = await requireBimGuest(this.repoRoot);
    await runRepositoryCargoTests(["semio-hub-bim", "semio-hub-bim-component"], this.repoRoot, this.invocation, rest, { ...process.env, SEMIO_BIM_GUEST_COMPONENT: component });
  }
}

class GuestInstanceCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    const { rest } = resolveTestLevel(segments, "quick");
    if (rest.length) throw Error("Unexpected BIM guest check arguments");
    await prepareRepositoryBrowserV1(this.repoRoot, this.invocation);
    await withPlaygroundSessionV1(this.repoRoot, this.invocation, "bim", async (session, _catalog, control) => {
      const plugin = session.plugins.find((entry) => entry.pluginId === session.registryPluginId);
      if (!plugin) throw Error("BIM playground has no guest module");
      await verifyBimGuest(browserProductRootsV1(this.repoRoot, "prototype").modules, plugin, control.signal);
      console.log("BIM editor and viewer opened, returned their configuration, and closed in Chromium");
    });
  }
}

class GuestRetainedCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    const inputPath = process.env.SEMIO_BIM_RETAINED_GUEST_INPUT;
    if (segments.length || !inputPath || !isAbsolute(inputPath)) {
      throw Error("Set SEMIO_BIM_RETAINED_GUEST_INPUT to the absolute path of the retained guest input JSON");
    }
    await withIssuedResourceControlV1(this.invocation, "bim:retained-guest", 240_000, async control => {
      const bytes = await readBoundedGuestFileV1(inputPath, 64 * 1024, control.signal);
      await runRetainedBimGuestV1(this.repoRoot, this.invocation, control, readRetainedGuestInputV1(JSON.parse(bytes.toString("utf8"))));
    });
  }
}

const router = new ScriptRouter(import.meta.dir)
  .register("test", TestScript)
  .register("guest-instance-check", GuestInstanceCheckScript)
  .register("guest-retained-check", GuestRetainedCheckScript);


await (process.argv[2] === "guest-retained-check"
  ? runRepoScriptMain(router, import.meta.url, {freshCapabilities:async argv=>retainedGuestCallerV1(router.repoRoot,argv,process.env)})
  : receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original, defaultCommand: "test" })));
