import type {ArtifactPublicationOptions} from "../../📤️publication/🟦️.ts";
import { defineScriptProviderV1, loadScriptProviderV1 } from "../../../🔌️providers/🟦️.ts";
import type { ScriptInvocation } from "../../../🧭️routing/📥️invocation/🟦️.ts";
import { retryArtifactCompilerTempfailV1 } from "../../🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts";
import { runContainedComponentPassV1 } from "../../🏗️native-build/🧯️warden-retry/🟦️.ts";
import type { WasmPackWebBuildOptions } from "../🟦️.ts";

/** 📨️ Carries one browser WASM package production request; the provider completes it with its selected storage, toolchain and dependency authority. */
export type WasmWebBuildRequestV1 = Omit<WasmPackWebBuildOptions, "postLink" | "storage" | "environment" | "cargoConfigurationSelectors" | "withCargoInputs"> & Readonly<{ invocation: ScriptInvocation; producer: "browser-canvas" | "browser-module"; onPublished?:ArtifactPublicationOptions["onPublished"] }>;

/** 🔌️ Produces and captures browser WASM packages under the authority an issuing parent selected for the whole script process. */
export interface WasmBuildProviderV1 {
  buildWeb(request: WasmWebBuildRequestV1): Promise<void>;
}

/** 🧷️ Names the port and the exact functions its implementation must expose. */
export const WASM_BUILD_PROVIDER_V1 = defineScriptProviderV1<WasmBuildProviderV1>("wasm-build", ["buildWeb"]);

/** 🕸️ Builds one browser WASM package and runs the declared consumer over the captured package. A build that ended only on units that waited too long for compiler admission or memory (typed `AdmissionTempfailErrorV1` evidence) runs again, each attempt contained so the owner stays open, while every run starts units, and ends after `tempfailStalledRuns` runs without one.
 * @see ../../🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts */
export async function buildAdmittedWasmWebV1(request: WasmWebBuildRequestV1): Promise<void> {
  const provider = await loadScriptProviderV1(WASM_BUILD_PROVIDER_V1), { control } = request;
  return retryArtifactCompilerTempfailV1(() => runContainedComponentPassV1(control, child => provider.buildWeb({ ...request, control: child })), { check: () => control.signal.throwIfAborted(), signal: control.signal });
}
