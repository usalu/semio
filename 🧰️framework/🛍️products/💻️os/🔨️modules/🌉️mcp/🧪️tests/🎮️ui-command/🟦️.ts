/** 🎮️ The `ui_command` fixture replayed by the TypeScript shell reducer and admitted by a third-party validator. */
import Ajv from "ajv";
import { describe, expect, it } from "vitest";
import { defaultShellState, reduce, type ShellCommand, type ShellState } from "../../../../../../🔨️modules/🐚️shell/🟦️.ts";
import mirror from "../../🧬️schema/🔣️.json" with { type: "json" };
import shell from "../../../🖥️shell/🧬️schema/🔣️.json" with { type: "json" };
import fixture from "../../🖥️ui/🧪️tests/🧫️fixtures/🎮️ui-command/🔣️.json" with { type: "json" };
import approvals from "../../🖥️ui/🧪️tests/🧫️fixtures/⛩️ui-command-approval/🔣️.json" with { type: "json" };

const at = (value: unknown, pointer: string): unknown => pointer.slice(1).split("/").reduce<unknown>((node, key) => (node as Record<string, unknown>)[key], value);

const SETUP_TYPES: Readonly<Record<string, string>> = { "plugin.register": "registerLoadedPlugin", "inference.setDocumentPort": "setDocumentInferencePort", "merge.setConflicts": "setConflicts" };

describe("ui_command fixture", () => {
  it("is admitted by the published input schema", () => {
    const validate = new Ajv({ strict: false }).compile(mirror.$defs.UiCommandInput);
    for (const row of fixture.cases) expect(validate({ command: row.id, arguments: row.arguments }), row.name).toBe(true);
  });

  it("reaches the same state through the TypeScript reducer", () => {
    let state: ShellState = defaultShellState();
    for (const row of fixture.cases) {
      if (!("command" in row)) continue;
      const result = reduce(state, row.command as ShellCommand, 0);
      expect(result.ok, row.name).toBe(true);
      if (!result.ok) continue;
      state = result.state;
      for (const [pointer, expected] of Object.entries(row.expect!)) expect(at(state, pointer), `${row.name} ${pointer}`).toEqual(expected);
    }
  });
});

describe("ui_command approval fixture", () => {
  it("is admitted by the published input schema with and without an approval handle", () => {
    const validate = new Ajv({ strict: false }).compile(mirror.$defs.UiCommandInput);
    for (const row of approvals.cases) {
      expect(validate({ command: row.id, arguments: row.arguments }), row.name).toBe(true);
      expect(validate({ command: row.id, arguments: row.otherArguments, approvalHandle: "appr_1" }), row.name).toBe(true);
    }
  });

  it("reaches the approved state through the TypeScript reducer", () => {
    for (const row of approvals.cases) {
      let state: ShellState = defaultShellState();
      for (const setup of row.setup as readonly { readonly id: string; readonly arguments: object }[]) {
        const prepared = reduce(state, { type: SETUP_TYPES[setup.id]!, ...setup.arguments } as ShellCommand, 0);
        expect(prepared.ok, row.name).toBe(true);
        if (prepared.ok) state = prepared.state;
      }
      const result = reduce(state, row.command as ShellCommand, 0);
      expect(result.ok, row.name).toBe(true);
      if (!result.ok) continue;
      for (const [pointer, expected] of Object.entries(row.expect)) expect(at(result.state, pointer), `${row.name} ${pointer}`).toEqual(expected);
      for (const pointer of row.absent) expect(at(result.state, pointer), `${row.name} ${pointer}`).toBeUndefined();
    }
  });
});

const variants = new Map(shell.$defs.ShellCommand.oneOf.map(variant => [(variant.properties.type as { readonly const: string }).const, variant]));

describe("shell argument contract", () => {
  it("admits every executed fixture command by the owned schema and refuses it without a required argument", () => {
    const ajv = new Ajv({ strict: false });
    for (const row of fixture.cases) {
      if (!("command" in row)) continue;
      const command = row.command as { readonly type: string };
      const variant = variants.get(command.type)!;
      const validate = ajv.compile({ ...variant, $defs: shell.$defs });
      expect(validate({ ...(row.arguments as object), type: command.type }), row.name).toBe(true);
      for (const name of variant.required.filter(name => name !== "type")) {
        const without: Record<string, unknown> = { ...(row.arguments as object), type: command.type };
        delete without[name];
        expect(validate(without), `${row.name} without ${name}`).toBe(false);
      }
    }
  });
});
