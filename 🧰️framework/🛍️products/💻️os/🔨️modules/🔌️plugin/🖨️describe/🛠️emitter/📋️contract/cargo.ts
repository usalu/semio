import { readBuildMode } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };

/** 🦀️ Declare the exact emitter compiler selection without loading artifact orchestration. */
export function descriptorEmitterCargoArgumentsV1(mode: unknown): readonly string[] {
  return Object.freeze(["--profile", readBuildMode(mode), "--bin", schema.definitions.Protocol.const.binary]);
}
