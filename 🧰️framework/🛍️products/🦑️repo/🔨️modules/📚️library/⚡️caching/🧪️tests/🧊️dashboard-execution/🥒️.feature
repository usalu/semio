@capability-dashboard-execution
@oracle-dashboard-ajv-sqlite-execution
@comparison-ordered-json-v1
Feature: The dashboard starts from an immutable installation that follows its sources
  The dashboard bootstrap installs the native executable once per mode as immutable bytes, starts it with the
  original process envelope and rebuilds only when the sources it was built from changed. The installation record,
  the source digest, the compiled freshness basis and the child declarations are judged by Ajv with the installation
  schemas, by an in-memory SQL database that decides the same questions independently, by the standard SHA-256 and by
  a second TOML parser. This is the hermetic reduction of what ran against the real repository: every tree is a frozen
  fixture below the case work directory, the repository is a private copy, and no scenario compiles the dashboard,
  schedules an Nx task graph or reads the developer's own installation.

  @id-native-launch-arguments-match-the-shared-vectors
  @level-fundamental
  @mode-conformance
  Scenario: Native launch arguments match the shared vectors while the build keeps compile and installation scheduling
    Given the execution vectors shared://🧊️dashboard-execution/🔣️.json
    When the launch arguments and the stale-capable controls of the vectors are classified and the dashboard project's targets are read
    Then each argument list selects the native arguments the vectors state, the compile target builds the semio binary and installation follows the build

  @id-dashboard-controls-install-missing-modes-once
  @level-fundamental
  @mode-differential
  Scenario: Dashboard controls install missing modes once and keep stale installed control access
    Given the execution vectors shared://🧊️dashboard-execution/🔣️.json
    When each control runs with an installation that is missing, stale or current and the owner's rebuild, check and spawn are observed
    Then the checks and rebuilds equal those an independent SQL decision derives, the native child starts only after a successful rebuild and a cancelled original stops it

  @id-the-source-digest-names-the-crate-closure
  @level-quick
  @mode-conformance
  Scenario: The source digest names the crate closure and changes only for compiled source vectors
    Given the execution vectors shared://🧊️dashboard-execution/🔣️.json
    When files of a frozen crate closure are edited, added, removed or only touched
    Then the captured roots equal the closure and the digest changes exactly for the vectors that state it

  @id-the-source-digest-retains-each-cargo-workspace
  @level-quick
  @mode-differential
  Scenario: The source digest retains each actual Cargo workspace and table-form inherited dependency
    Given the Cargo workspace vectors shared://🧊️dashboard-execution/🧱️workspaces.json
    When a path dependency inherits package metadata and table-form dependencies from another workspace and one file after the other is touched
    Then the captured roots and manifests equal the vectors, the lock of the declared workspace is among them and only the files the vectors state change the digest

  @id-invalid-installation-metadata-is-recovered-before-stale-capable-controls
  @level-quick
  @mode-differential
  Scenario: Observation and stop controls recover invalid installation metadata
    Given the execution vectors shared://🧊️dashboard-execution/🔣️.json
    When an installation record is missing, unreadable or invalid for this host and mode
    Then an independent SQL decision and the owner agree whether it is installed, the stale reason is the one the vectors state and a stale-capable control stays available

  @id-atomic-source-replacement-with-preserved-timestamps-is-stale
  @level-quick
  @mode-differential
  Scenario: Atomic edits retain source freshness despite preserved timestamps
    Given the Cargo workspace vectors shared://🧊️dashboard-execution/🧱️workspaces.json
    When a source file or an exact dependency workspace manifest is replaced by equal-size bytes with its timestamp preserved
    Then device, inode and nanosecond metadata make the digest differ exactly where an independent SQL decision says it must

  @id-installation-staleness-ignores-publication-bytes
  @level-long
  @mode-conformance
  Scenario: Installation staleness excludes publication bytes and records genuine source changes
    Given the execution vectors shared://🧊️dashboard-execution/🔣️.json
    When executables are published and installed and sources are then edited and added
    Then publishing other bytes is not a source change and an edit or an added file is reported with its file count

  @id-the-installation-receipt-binds-mode-bytes-and-permissions
  @level-long
  @mode-differential
  Scenario: The installation receipt binds the selected mode to exact finite tools bytes and permissions
    Given the execution vectors shared://🧊️dashboard-execution/🔣️.json
    When an executable is published and installed
    Then the record validates against the installation schema and names the mode, the exact bytes, the permissions and the compiled basis

  @id-immutable-installation-preserves-old-bytes
  @level-long
  @mode-differential
  Scenario: An immutable installation preserves old bytes and reuses an identical published executable
    Given the execution vectors shared://🧊️dashboard-execution/🔣️.json
    When a first and then a second executable are published and installed
    Then each installed address equals the independent SHA-256 digest of its bytes and the first bytes stay in place

  @id-the-installed-finite-dashboard-retains-the-original-handoff
  @level-long
  @mode-conformance
  Scenario: The installed finite dashboard retains authored capabilities and the original deadline through its child lifetime
    Given the execution vectors shared://🧊️dashboard-execution/🔣️.json
    When a dashboard control runs under an original process envelope that authored its policy and capabilities
    Then the child receives the same policy and capabilities, a deadline that is not extended and no build graph

  @id-authored-build-requests-close-before-original-birth
  @level-quick
  @mode-differential
  Scenario: Bootstrap closes exact authored build and compile requests before the original is born
    Given the execution vectors shared://🧊️dashboard-execution/🔣️.json
    When the descendants of each authored request are closed and granted to every tool and mode
    Then the descendants equal those an independent recursive SQL query derives and an undeclared selection is refused

  @id-malformed-or-unowned-child-declarations-are-refused
  @level-quick
  @mode-differential
  Scenario: Bootstrap refuses malformed or unowned authored child declarations
    Given the execution vectors shared://🧊️dashboard-execution/🔣️.json
    When the owner's declaration is made malformed or foreign in each way the vectors list
    Then every one of them is refused by the bootstrap and the orchestration schema agrees where it can judge

  @id-closed-source-and-native-leaves-carry-no-child-authority
  @level-quick
  @mode-differential
  Scenario: Bootstrap accepts closed source and native leaves without child authority
    Given the execution vectors shared://🧊️dashboard-execution/🔣️.json
    When a closed declaration is read for each leaf the vectors list
    Then the execution schema and the bootstrap accept the same leaves and they carry no descendants

  @id-the-package-root-resolves-the-physical-authored-owner
  @level-fundamental
  @mode-differential
  Scenario: The bootstrap package root resolves the physical authored owner after relocation
    Given the execution vectors shared://🧊️dashboard-execution/🔣️.json
    When the bootstrap resolves the dashboard package root
    Then it is the workspace-relative owner the vectors state, a plain file names the owner project and the schema accepts the owner

  @id-a-moved-freshness-basis-is-never-exported
  @level-quick
  @mode-conformance
  Scenario: An artifact whose freshness basis moved while it compiled is never exported
    Given the compiled-basis vectors shared://🧊️dashboard-execution/🧾️compiled.json
    When a basis file changes while its digest is unknown
    Then its unknown digest keeps the artifact stale even after the bytes come back and the export refuses before anything is written

  @id-compiled-files-change-exactly-when-missing-or-touched-with-other-bytes
  @level-quick
  @mode-differential
  Scenario: A file of the freshness basis is changed exactly when it is missing or touched after the build started with other bytes
    Given the compiled-basis vectors shared://🧊️dashboard-execution/🧾️compiled.json
    When each mutation of the vectors is applied to a recorded fixture tree
    Then an independent SQL decision and the owner agree which compiled files changed and the installation is also stale on its stat digest

  @id-a-current-artifact-answers-only-while-its-bytes-and-permissions-hold
  @level-quick
  @mode-conformance
  Scenario: A current artifact answers its executable only while its recorded bytes and permissions are in place
    Given the compiled-basis vectors shared://🧊️dashboard-execution/🧾️compiled.json
    When its executable is kept, removed, resized or re-permissioned
    Then it answers the executable only when it is in place

  @id-build-is-a-cacheable-artifact-producer-with-one-record-schema
  @level-fundamental
  @mode-conformance
  Scenario: Build is a cacheable artifact producer whose only output is the artifact directory
    Given the compiled-basis vectors shared://🧊️dashboard-execution/🧾️compiled.json
    When the targets of the dashboard project and both records are read
    Then build caches and outputs only the artifact directory, install does not cache and both records share one schema that requires the compiled basis with its digests

  @id-installing-a-named-artifact-answers-without-the-tools-store
  @level-quick
  @mode-conformance
  Scenario: Installing an artifact the installation already names answers without the tools store
    Given the compiled-basis vectors shared://🧊️dashboard-execution/🧾️compiled.json
    When an installation names the same artifact and a missing, foreign or stale artifact is installed
    Then the first answers at once and refreshes only its record and the others are refused

  @id-a-build-of-a-current-artifact-runs-no-nested-compile
  @level-quick
  @mode-conformance
  Scenario: A build of a current artifact runs no nested compile
    Given the compiled-basis vectors shared://🧊️dashboard-execution/🧾️compiled.json
    When the build task runs on a current and on a stale artifact
    Then the current one answers its executable and says so in one line while the stale one goes on to build

  @id-a-cold-launch-is-decided-by-installation-and-source-state
  @level-quick
  @mode-differential
  Scenario: A cold launch rebuilds exactly an absent or stale installation
    Given the cold-launch vectors shared://🧊️dashboard-execution/❄️cold-start.json
    When installations that are absent, invalid, naturally stale and current are examined
    Then an independent SQL decision and the owner agree which of them are cold
