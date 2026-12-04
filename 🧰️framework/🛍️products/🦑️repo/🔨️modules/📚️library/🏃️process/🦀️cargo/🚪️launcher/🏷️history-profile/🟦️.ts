import { cargoRequestedProfileV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🔒️lease/🟦️.ts";
import { unitHistoryProfileV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts";
import type { CargoProfileRenderedConfigurationV1 } from "../../../../🏗️build/🎚️mode/🦀️profile/🟦️.ts";

/** 🏷️ Keys broker history by the profile actually held by the consumed configuration. */
export function repositoryCargoHistoryProfileV1(args: readonly string[], profile: CargoProfileRenderedConfigurationV1 | null): string {
  if (!profile) throw Error("Actual consumed Cargo profile required for broker history");
  if (profile.plan.role !== "component" && profile.plan.role !== "browser") return profile.plan.profile;
  const head = args.slice(0, args.indexOf("--") < 0 ? args.length : args.indexOf("--"));
  const nextest = head[0] === "nextest" || head[0] === "llvm-cov" && (head[1] === "nextest" || head[1] === "nextest-archive");
  const selected = nextest ? head.flatMap((arg, index) => arg === "--cargo-profile" ? [head[index + 1]] : arg.startsWith("--cargo-profile=") ? [arg.slice(16)] : []) : [cargoRequestedProfileV1(args)];
  if (selected.length !== 1 || selected[0] !== profile.plan.profile) throw Error("Actual consumed Cargo profile required for broker history");
  return unitHistoryProfileV1(profile.plan.profile, profile.plan.target.lto);
}
