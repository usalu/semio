@capability-cargo-workspace-ownership
@oracle-cargo-workspace-ownership-toml-glob
@comparison-ordered-json-v1
Feature: Exact Cargo workspace package ownership
  A Cargo package names the workspace that owns it, and a workspace publishes exactly the packages that name it.
  A nested workspace never claims a package of its ancestor, a package outside the general module prefix keeps its
  explicit owner, and a publication that changes nothing in substance leaves the authored order of the members alone.
  The reference reads every manifest with iarna TOML and Bun's built-in TOML reader, admits members with fast-glob,
  resolves each `package.workspace` path itself and decides the memberships and the exclusions as SQL on an
  in-memory SQLite database, so it shares no code with the Cargo workspace library.

  @id-nested-workspace-excludes-ancestor-owned-packages
  @level-quick
  @mode-differential
  Scenario: A nested workspace depends on a package owned by its ancestor
    Given physically nested packages with explicit distinct workspace owners as in shared://🪆️ownership/🔣️.json
    When the nested workspace publishes its current membership
    Then each foreign-owned package directory is excluded from automatic membership
    And current members and explicit package owners remain unchanged
    And selected-only publication still reads actual ancestor ownership
    And existing authored exclusions are retained by selected publication

  @id-workspace-owns-exact-packages-outside-its-general-prefix
  @level-quick
  @mode-differential
  Scenario: A workspace owns exact packages outside its general module prefix
    Given exact manifest inputs for the owned extension packages
    When current workspace membership is published
    Then those packages retain their owner and explicit membership
    And independent TOML and glob implementations admit every authored framework member

  @id-selected-publication-preserves-authored-member-order
  @level-quick
  @mode-differential
  Scenario: Selected publication preserves an equivalent authored member order
    Given a workspace whose authored members are listed in reverse order
    When selected publication checks and writes an equivalent membership
    Then the manifest is left byte for byte unchanged
    And a changed exclusion is written while the authored member order is kept
