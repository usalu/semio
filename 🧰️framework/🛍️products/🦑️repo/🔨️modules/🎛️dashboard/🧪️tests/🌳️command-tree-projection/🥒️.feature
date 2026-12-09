@capability-repo.dashboard.command-tree
@no-oracle-repo-dashboard-command-tree
@comparison-ordered-json-v1
Feature: One workspace always projects the same dashboard command tree
  The dashboard discovers what it can run by walking a repository: every `📋️project.json` target
  becomes a registry command and a wizard path whose first step is the verb its name begins with (`task` for any other
  name), whose middle steps are the taxonomy segments of the manifest's directory with the noise
  segments dropped and whose last step is the exact target name, and the repo
  domain contributes its own branches — one branch per ticket found under
  `.🧬semio/🦑️repo/🎫️tickets` with its show, files, close and reopen actions, a goals branch, an
  analyze branch per scope, a tree branch per projection and the statute catalog. A repo leaf
  carries the action key the Rust domain crates answer in a managed task. The projection is the JSON document
  `🧬️schema/🔣️.json` describes. See `repo-dashboard-command-tree`.

  @id-the-fixture-workspace-projects-its-command-tree
  @level-fundamental
  @mode-conformance
  Scenario: A frozen workspace projects one command tree
    Given the workspace vector shared://🌳️command-tree-projection/🏗️workspace.json
    When each implementation materialises the workspace and discovers its command tree
    Then every implementation projects the same tree document, with the nx targets first, each leaf naming its registry command id, and the repo-domain branches carrying their action keys

  @id-the-projection-does-not-depend-on-directory-order
  @level-quick
  @mode-property
  Scenario: The projection does not depend on the order the workspace files were written in
    Given the workspace vector shared://🌳️command-tree-projection/🏗️workspace.json
    When each implementation materialises the workspace twice, once in the given order and once in the reversed order, and discovers the command tree of both
    Then every implementation projects the same tree document for both orders, because the walk sorts by verb order at the root and alphabetically below it

  @id-a-selected-renderer-runs-its-registered-target
  @level-quick
  @mode-conformance
  Scenario Outline: A selected renderer of a playground runs its registered build target
    Given the canonical catalog registers a playground variant and two examples
    When a developer selects <renderer> and an example
    Then the dashboard runs <target> through Nx
    And the selected example is passed through the shell preference contract
    And browser renderers use their distinct registered ports

    Examples:
      | id          | renderer    | target                       |
      | react       | react       | dev-variant-react-prototype  |
      | wgpu-wasm   | wgpu-wasm   | dev-variant-wgpu-prototype   |
      | wgpu-native | wgpu-native | run-variant-native-prototype |
