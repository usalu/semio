
🧰️framework/🔨️modules/🐚️shell/🤖️generated/🟦️.ts
  generator: ?
  DockUiState: lacks dock  (🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧬️schema/🧭️anchors-and-layout/🦀️.rs, changed 23.12 04:11)
  LayoutNode: lacks stack  (🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧬️schema/🧭️anchors-and-layout/🦀️.rs, changed 23.12 04:11)
  ShellCapability: lacks destructive  (🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧬️schema/🛰️capabilities/🦀️.rs, changed 23.12 05:01)
  ShellCommand: lacks setUiLocale, setUiThemeId, setUiAppearance, resolveConflict, setUiLayout, setUiTerminology, setOperationRevealDelay, setKeybinding, resetKeybinding  (🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧬️schema/🎮️shell-command/🦀️.rs, changed 23.12 06:25)
  ShellError: lacks keybindingConflict  (🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧬️schema/📣️events-and-errors/🦀️.rs, changed 23.12 06:25)
  ShellState: lacks observedWindows, selectionRoutesByWindow, uiLocale, uiThemeId, uiAppearance, uiLayout, uiTerminology, operationRevealDelayMs, keybindingOverrides, observedKeybindings  (🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧬️schema/📋️shell-state/🦀️.rs, changed 23.12 06:25)

🧰️framework/🔨️modules/🎭️actor/🤖️generated/🎭️actor/🟦️.ts
  generator: repo run @semio-tech/framework-actor-rs:typegen
  JobReplayRoute: lacks request_schema, request_version, request_digest  (🧰️framework/🔨️modules/🎭️actor/💼️job/📨️publication/🧭️replay-routes-and-policy/🦀️.rs, changed 20.12 16:53)
  Mailbox: lacks lanes  (🧰️framework/🔨️modules/🎭️actor/📖️vocabulary/📬️turn-result-and-mailbox/🦀️.rs, changed 20.12 13:35)
  Payload: lacks continueOriginalCall, jobReplay  (🧰️framework/🔨️modules/🎭️actor/📖️vocabulary/✉️envelope-and-payload/🦀️.rs, changed 20.12 13:35)

🧰️framework/🔨️modules/🛂️manifest/🤖️generated/🪪️manifest/🟦️.ts
  generator: repo run @semio-tech/framework-rs:generate
  ActionDefinition: lacks repeatMerges  (🧰️framework/🔨️modules/🛂️manifest/🕹️actions/📇️action-definition/🦀️.rs, changed 24.12 19:48)
  AppDefinition: lacks utilityGroups  (🧰️framework/🔨️modules/🛂️manifest/🧱️app-surface/🧬️app-definition/🦀️.rs, changed 24.12 13:54)
  QuotaSchema: lacks minimumMemoryBytes  (🧰️framework/🔨️modules/🎠️kernel/🪪️identity/🦀️.rs, changed 23.12 16:34)
  UiInputNode: lacks maxLength, maxBytes  (🧰️framework/🔨️modules/🖱️ui/📜️declaration/🧩️ui-graph/⌨️input-select-toggle-and-group-nodes/🦀️.rs, changed 23.12 22:02)
  UiNode: lacks componentScene  (🧰️framework/🔨️modules/🖱️ui/📜️declaration/🧩️ui-graph/🧬️ui-node-enum/🦀️.rs, changed 20.12 15:12)

14 types in 3 generated files lag their Rust source
