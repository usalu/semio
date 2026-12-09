/** 🔧️ `setup` TypeScript owner: the native `repo setup` answers every subcommand itself except `deps`, which it hands to this script.
 * @see 📜️script.ts
 * @see 🦀️.rs
 */
import {linuxHostLibcV1} from "./🐧️libc/🟦️.ts";
export {linuxHostLibcV1,linuxNativeLibcV1} from "./🐧️libc/🟦️.ts";
import { NativeDependenciesScript } from "../../⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/🟦️.ts";
import { dispatchSubcommand } from "../../🚨️policy/🔀️subcommand/🟦️.ts";
import { Script } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

//#region 🔖️SetupScript
export class SetupScript extends Script {
  async run(segments: string[]): Promise<void> {
    await dispatchSubcommand(
      segments,
      { deps: (rest) => new NativeDependenciesScript(this.root, this.repoRoot, this.invocation).run(rest) },
      "repo ./📜️script.ts setup deps <environment>",
    );
  }
}
//#endregion 🔖️SetupScript
