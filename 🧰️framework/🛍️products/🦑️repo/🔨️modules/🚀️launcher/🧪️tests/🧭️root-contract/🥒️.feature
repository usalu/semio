@capability-repo-launcher-root-contract
@oracle-python-stdlib-launcher-root
@comparison-ordered-json-v1
Feature: The repository root is found the same way everywhere
  The root of the repository is the nearest directory that holds both markers and a package.json that
  declares workspaces, searched upwards for at most 32 directories. The corpus of the workspace module
  is shared by the TypeScript, shell and PowerShell resolvers, and the reference walks the ancestry
  with the Python standard library only. A malformed package.json is refused instead of skipped.

  @id-corpus-resolves-the-nearest-root
  @level-fundamental
  @mode-differential
  Scenario: Every corpus case resolves to the expected root or to none
    Given the shared workspace corpus of the workspace module
    When the launcher resolves each start directory
    Then it finds the nearest directory with paired markers and declared workspaces
    And the reference walk over the same directories finds the same root

  @id-malformed-package-is-refused
  @level-quick
  @mode-error
  Scenario: A malformed package.json is refused instead of skipped
    Given the corpus rows with a malformed package.json
    When the launcher resolves their start directories
    Then the resolution fails with a reason that is not a missing root

  @id-final-path-reads-as-the-shell-spelling
  @level-fundamental
  @mode-conformance
  Scenario: A Windows final path reads as the shell spelling
    Given the final paths shared://🧭️root-contract/🔣️.json
    When the launcher names the worktree
    Then the Win32 file namespace prefix goes, a UNC volume keeps its two leading separators and any other text stays

  @id-environment-chooses-the-start-first
  @level-quick
  @mode-conformance
  Scenario: The environment chooses the start before the working directory
    Given the start vectors shared://🧭️root-contract/🔣️.json
    When the launcher picks where the search begins
    Then SEMIO_WORKSPACE_ROOT wins over REPO_ROOT and both win over the working directory

  @id-repository-prefix-preserves-every-operand
  @level-quick
  @mode-conformance
  Scenario: The leading selector preserves every operand of the shared startup vectors
    Given the shared startup vectors of the native entrypoint
    When the launcher splits the leading repository selector
    Then the root and the remaining operands equal the vector or the refusal names its reason
