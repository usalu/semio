/** 🧭️ Which declaration a surface dispatch id resolves to, over `🧫️fixtures/🧭️command-resolution.json`; the Rust twin `resolve_declared_command_address` reads the same rows. */
import { describe, expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🧭️command-resolution.json";
import { resolveProgramCommandAddressV1, type CommandResolutionTargetV1 } from "../../🔁️host-effects-choices-and-fault-notices/🟦️.ts";

const ids = (values: readonly string[]) => values.map((id) => ({ id }));
const target = (activeModeId: string | null): CommandResolutionTargetV1 => ({
  pluginId: fixture.pluginId,
  app: {
    id: fixture.app.id,
    actions: ids(fixture.app.actions),
    commands: ids(fixture.app.commands),
    modes: fixture.app.modes.map((mode) => ({ id: mode.id, commands: ids(mode.commands) })),
    windowKinds: [{ actions: ids(fixture.app.windowKindActions) }],
  },
  activeModeId,
});

describe("🧭️ command resolution", () => {
  for (const row of fixture.cases) {
    test(row.name, () => {
      expect(resolveProgramCommandAddressV1(target(row.activeModeId), row.id)).toEqual(row.expected);
    });
  }
});
