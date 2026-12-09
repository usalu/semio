@capability-repo-launcher-install-contract
@oracle-sqlite-launcher-install
@comparison-ordered-json-v1
Feature: Public launcher installers delegate to native bootstrap
  The public Bash and PowerShell launcher entries forward their destination, unparsed and unsplit, to the
  native bootstrap action, the fleet provision calls the same action, and a cold setup installs through
  its own seed while the existing launcher stays intact. SQLite, evaluating the same vectors in
  shared://📥️install-contract/🔣️.json as SQL, states what every entry must have done.

  @id-installer-dispatch-shares-mode
  @level-fundamental
  @mode-conformance
  Scenario: The documented native installer dispatch and fleet routes share the authored launcher mode
    Given the Bash and PowerShell entries, the native bootstrap and the fleet provision scripts of the checkout
    When their sources are read
    Then every entry dispatches the launcher mode of the install schema, names the destination option and defaults to the schema's directory
    And no source mentions a Go mirror, a Go root, a Go toolchain override or the installers of the removed layout

  @id-bash-forwards-destination
  @level-quick
  @mode-differential
  Scenario: The Bash entry forwards its destination without parsing or word splitting
    Given a caller chooses a destination with spaces or non-ASCII characters, or none, from shared://📥️install-contract/🔣️.json
    When the Bash launcher entry runs
    Then the native launcher action receives the same directory as one argument, or none

  @id-powershell-forwards-destination
  @level-quick
  @mode-differential
  Scenario: The PowerShell entry forwards its destination without parsing or word splitting
    Given a caller chooses a destination with spaces or non-ASCII characters, or none, from shared://📥️install-contract/🔣️.json
    When the PowerShell launcher entry runs
    Then the native launcher action receives the same directory as one argument, or none

  @id-cold-setup-keeps-launcher
  @level-quick
  @mode-differential
  Scenario: Cold setup installs through its own seed and leaves the existing launcher intact
    Given a warm, a cold and an interrupted setup from shared://📥️install-contract/🔣️.json
    When the native Bash bootstrap installs the repository launcher
    Then the existing launcher still points at its original target, a seed exists only for a cold setup and the install command is the first call

  @id-windows-cold-setup-restores-path
  @level-quick
  @mode-differential
  Scenario: Windows cold setup preserves the launcher, restores PATH and removes every owned seed
    Given a warm, a cold and an interrupted setup from shared://📥️install-contract/🔣️.json
    When the native PowerShell bootstrap installs the repository launcher
    Then the status is the status of the install, the seed is removed, the PATH is restored and the executable that ran is the verified one for a warm setup

  @id-seed-compilation-locates-rustup
  @level-fundamental
  @mode-differential
  Scenario: Seed compilation locates a provisioned rustup from the managed home or an absolute PATH entry
    Given a managed cargo home and a tools directory that hold a rustup executable
    When the bootstrap looks for rustup
    Then it finds the one in an absolute PATH entry, ignores empty and relative entries, refuses when none is absolute and prefers the managed cargo home
