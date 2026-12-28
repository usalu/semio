/** 🌤️ Resolve the authored or explicitly selected environment for a thermal view.
 * @see ../../../🧬️schema/🔣️.json */
import type { Asset, Environment, EnvironmentPreset, Slug } from "../../../🧬️schema/🟦️.ts";

/** 🎯️ Explicit preset takes precedence over the authored reference; no reference leaves the solver to use the asset's environment. */
export function resolveThermalEnvironment(asset: Asset, presets: ReadonlyMap<Slug, EnvironmentPreset>, explicit?: Slug): Environment | undefined {
  const choice = explicit ?? asset.thermal.referenceEnvironment;
  if (choice === undefined || typeof choice !== "string") return choice;
  const found = presets.get(choice);
  if (found === undefined) throw new Error(`unknown environment preset ${choice}; presets: ${[...presets.keys()].join(", ")}`);
  return found.environment;
}
