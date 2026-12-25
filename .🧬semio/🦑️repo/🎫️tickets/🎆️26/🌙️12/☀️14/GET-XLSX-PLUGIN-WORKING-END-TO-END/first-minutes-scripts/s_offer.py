exec(open("apply.py", encoding="utf-8").read())
SA = E + "🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🟦️.tsx"
edit(SA, "  return (action.args ?? []).some((arg) => arg.presentation?.kind !== \"hidden\");\n}\n", """  return (action.args ?? []).some((arg) => arg.presentation?.kind !== "hidden");
}

/** 🚀️ True when a palette or menu entry has to ask before it runs: a user-facing argument has no default. A command whose
 * arguments all have defaults runs at once; its form stays reachable from the command panel. */
export function actionNeedsAnswer(action: Pick<ActionDefinition, "args">): boolean {
  return (action.args ?? []).some((arg) => arg.presentation?.kind !== "hidden" && (arg.default === undefined || arg.default === null) && !(arg.schema.kind === "boolean" && !arg.nullable));
}

/** 💬️ The label of an entry as a menu offers it: one ellipsis where it asks before it runs or its author wrote one, never two. */
export function offeredActionLabel(label: string, asks: boolean): string {
  const bare = label.replace(/\\s*(?:…|\\.\\.\\.)+$/u, "");
  return asks || bare !== label ? `${bare}…` : bare;
}
""")
S = E + "🏛️ShellHost/📋️panel-hosting/🔸️search-items/🟦️.tsx"
edit(S, 'import { actionRequiresStagedForm } from "../../../🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🟦️.tsx";', 'import { actionNeedsAnswer, actionRequiresStagedForm, offeredActionLabel } from "../../../🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🟦️.tsx";')
edit(S, 'resolveWindowActions } from "@semio-tech/framework";', 'resolveWindowActions, effectiveActionArgs } from "@semio-tech/framework";')
edit(S, """      const argCarrying = actionRequiresStagedForm(definition);
      items.push({
        id: `command.""", """      const argCarrying = actionNeedsAnswer(definition);
      items.push({
        icon: definition.iconId ? <Icon icon={definition.iconId} size="small" /> : undefined,
        id: `command.""")
edit(S, "return argCarrying ? `${resolved}…` : resolved; })(),", "return offeredActionLabel(resolved, argCarrying); })(),")
edit(S, """          onCommand(address);
        },""", """          if (actionRequiresStagedForm(definition)) onCommand(address, effectiveActionArgs(definition.args, {}));
          else onCommand(address);
        },""")
edit(S, """        const argCarrying = actionRequiresStagedForm(definition);
        const label = resolveAppLabel(""", """        const argCarrying = actionNeedsAnswer(definition);
        const label = resolveAppLabel(""")
edit(S, "          label: argCarrying ? `${label}…` : label,\n", "          label: offeredActionLabel(label, argCarrying),\n          icon: definition.iconId ? <Icon icon={definition.iconId} size=\"small\" /> : undefined,\n")
edit(S, "category: ribbonParentLabel(category) ?? category,", "category: ribbonParentLabel(category) ?? commandCategoryLabel(category),")
edit(S, "onAction({ controllerId: session.app.controllerId, action: definition.id, args: { windowId: owner.id } });", "onAction({ controllerId: session.app.controllerId, action: definition.id, args: { ...(actionRequiresStagedForm(definition) ? effectiveActionArgs(definition.args, {}) : {}), windowId: owner.id } });")
CR = E + "🛠️ShellHelpers/🎛️command-registry/🟦️.tsx"
web(CR, "function menuCategoryLabel(category: string): string | undefined {", "export function menuCategoryLabel(category: string): string | undefined {")
web(CR, "import { actionRequiresStagedForm, stagedArgTreeItem } from \"../🪟️window-panes/📝️staged-args/🟦️.tsx\";", "import { actionRequiresStagedForm, offeredActionLabel, stagedArgTreeItem } from \"../🪟️window-panes/📝️staged-args/🟦️.tsx\";")
web(CR, "label: `${entry.definition.label}…`,", "label: offeredActionLabel(entry.definition.label, true),")
WP = E + "🛠️ShellHelpers/🪟️window-panes/🟦️.tsx"
web(WP, "import { actionRequiresStagedForm, stagedArgTreeItem } from \"./📝️staged-args/🟦️.tsx\";", "import { actionRequiresStagedForm, offeredActionLabel, stagedArgTreeItem } from \"./📝️staged-args/🟦️.tsx\";\nimport { menuCategoryLabel } from \"../🎛️command-registry/🟦️.tsx\";")
web(WP, "ribbonParentLabel(category) ?? category);", "ribbonParentLabel(category) ?? menuCategoryLabel(category) ?? category);")
web(WP, "actionRowLabel(`${action.label}…`, action.description),", "actionRowLabel(offeredActionLabel(action.label, true), action.description),")
MB = E + "🍔️MenuBar/🟦️.tsx"
edit(MB, "return { id, label: uiDataLabel(entry.label), shortcut:", "return { id, label: uiDataLabel(entry.label), icon: entry.icon, shortcut:")
