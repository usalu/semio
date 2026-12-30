import React from "react";
import { afterEach, expect, it, vi } from "vitest";
import Ajv2020 from "ajv/dist/2020";
import { actionSemanticsForKind, createMemoryStoragePort } from "@semio-tech/framework";
import { createShellScope, ShellScopeProvider, Tree } from "@semio-tech/ui-react";
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { buildCommandCategoryTree, type ResolvedCommand } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎛️command-registry/🟦️.tsx";
import fixture from "../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️svg-file/🧪️tests/🔣️.json";
import schema from "../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️svg-file/🧪️tests/🧬️.json";

afterEach(cleanup);

for (const locale of ["en", "de"] as const) it(`the real staged command form executes the authored SVG default in ${locale}`, () => {
  expect(new Ajv2020().validate(schema, fixture)).toBe(true);
  const entry: ResolvedCommand = {
    address: { owner: { app: { pluginId: "procedural", appId: "generation2d" } }, commandId: fixture.command },
    definition: {
      id: fixture.command, label: fixture.labels[locale], category: "transfer", iconId: "wrench",
      semantics: actionSemanticsForKind("shell"), kind: "shell", keybindings: [], inPalette: true,
      args: [{ id: "format", label: "Format", required: true, default: fixture.default,
        schema: { kind: "string", options: fixture.formats.map(row => ({ value: row.id, label: row.labels[locale] })) } }],
    },
  };
  const execute = vi.fn();
  const tree = buildCommandCategoryTree([entry], null, {}, execute, vi.fn(), vi.fn(), vi.fn());
  const action = tree.sections[0].actions![0];
  if (action.kind === "checkbox") throw Error("Expected an Execute button");
  expect(action.disabled).toBe(false);
  const scope = createShellScope({ shellId: "svg-command", initialLocale: locale, storage: createMemoryStoragePort() });
  const view = render(<ShellScopeProvider scope={scope}><Tree sections={tree.sections} /></ShellScopeProvider>);
  expect(view.container.querySelector('[role="combobox"]')).toBeTruthy();
  const button = view.container.querySelector(`[id="${action.id}"]`);
  expect(button).toBeTruthy();
  fireEvent.click(button!);
  expect(execute).toHaveBeenCalledOnce();
  expect(execute).toHaveBeenCalledWith(entry, { format: "svg" });
});
