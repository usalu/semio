# Artifact panels hold only the artifact tree

## Static law (plugin-consistency)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🧩️plugin-consistency/🌳️artifact-tree`: `policyArtifactPanelTreeBreaches(repoRoot)`, kind `app-plugin/artifact-panel-tree`, priority high, exact line.
- Scope: non-test `.rs` below `📌️panels/<dir>/` where `<dir>` is `🗿️artifact` or declares `kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID)`.
- Flags calls of `tree_item_with_action`, `tree_item_with_action_draggable`, `activation_target`, `button`, `toggle`, `input`, `select`, `slider`, `number_stepper`, `vector_input`, `color_input`, `icon_select`. No allowlist.
- Blind spot: a mutating verb behind `row_target(...)`, and bodies that are not a tree.

## Rendered-tree law (plugin SDK test laws)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-instance-laws/🌳️artifact-panel-tree-law`: `assert_artifact_panel_tree(&AppDefinition, projection)`.
  1. root is `tree`; 2. descendants only `treeSection`/`treeItem`; 3. `target.activation` resolves in the definition (app + window kind actions + injected interaction verbs) to View or Interaction, never Mutation/Shell/History/Clipboard or undeclared (command); 4. an activation without entity args fails.
- Language-agnostic corpus `🔣️.json` (11 cases) + Rust tests incl. a negative test on a planted mutating row.
- Automatic gate: `render_registered_fixture_app_over` calls `gate_artifact_panel_render` whenever the rendered body key is the artifact panel body of the app's own definition (`PluginApp::fixture_app_definition`, `AppActionRegistry::definition`). Every editor test that renders that body through `render_registered_fixture_app` on a registry-backed app is gated; `observe_registered_fixture_app` is not.
- Test `the_artifact_panel_is_only_the_artifact_tree` added to the 18 previously ungated editors (equation, wfc 2d/grid2d/bitmap/3d/grid3d, generation2d/3d, flow, gisterrain, playground, process3d, lowpoly, cad, playbook, raster, puzzle2d, space).

## Versus stdio `check_artifact_tree_contract`
Equivalent: both reject any non-tree-row node in the body.
Differences:
- stdio accepts a `treeSection`/`treeItem` root; the law demands a `tree` root.
- stdio checks no verbs, kinds or args; the law checks activation kind and entity args.
- stdio checks the manifest (Workbench group, `ARTIFACT_TREE_BODY_KEY`, no tab children, interaction domain); the law only locates the tab (recursively) and ignores group, body key and domain.
- stdio renders via `E::render` on the reference document with no mounted app; the law judges the mounted app's projection.
- stdio requires a non-empty tree (first section has an item); the law accepts empty.
- stdio walks typed `BuiltNode`s; the law walks the JSON projection (which also rejects rejected children).

## Unverified
Nothing built or run yet for the Rust side (see report).

## Arg setter law (static TypeScript)
- `🧩️plugin-consistency/🧷️arg-setters`: `policyArgSetterBreaches(repoRoot)`, kind `app-plugin/arg-setter-declaration`, priority high, wired in `🧭️breaches`.
- AppBuilder setters: `.action_args(id, vec![..])` (needs a declared action, searches only `actions`) and `.command_args(id, vec![..])` (needs a declared command); an undeclared id silently drops the args.
- Scope: the `✏️editor` folder (else the file). Declarations: `.mutation/.view_action/.shell_action`, `ActionDefinition::*`/literal, `.app_command/.mutation_command/.view_command/.shell_command`, `CommandDefinition::*`/literal.
- Breach: id declared nowhere, or only as the other kind. Constants resolve in scope, else by unique repo-wide name. Unresolvable setter ids are skipped and counted; a scope with an opaque declaration (`.command(helper())`, unresolved constant) reports only wrong-kind breaches. Context-menu `Menu::action_args(id, DslValue)` is ignored (only `vec!` args count).
- Corpus: `🧷️setters/🔣️.json` (6 cases, bun test 15 pass with the other new laws). No Python oracle.
- Real run over `✏️s/🔌️plugins`: 0 breaches, 48 skipped.
