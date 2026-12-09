@capability-dashboard-dispatch
@oracle-dashboard-toml-dispatch
@comparison-ordered-json-v1
Feature: Dashboard test dispatch retains the current execution context
  The dashboard test routes receive one invocation and one cancellation signal, select their native owners and run their suites in a fixed order. Independent TOML, JSON Schema, compiler and SQLite readers judge the routes. See `shared://🎛️dispatch/🔣️.json`.

  @id-a-selected-test-suite-shares-one-current-execution-context
  @level-quick
  @mode-conformance
  Scenario Outline: A selected test suite shares one current execution context
    Given the vector shared://🎛️dispatch/🔣️.json, the current dashboard test command and a received invocation
    When the developer selects <suite>
    Then executable selection receives that invocation's workspace and execution context
    And each selected native, owned or installed route receives the same context
    And authority checking runs before the selected suite
    And authority checking retains the installed executable reader until its process completes
    And authority checking receives the invocation and cancellation signal through the owned process runner
    And an authority process refusal releases its reader and prevents the selected suite from starting
    And every Bun test process retains the invocation and cancellation signal through the owned process runner

    Examples:
      | id         | suite      |
      | authority  | authority  |
      | execution  | execution  |
      | coverage   | coverage   |
      | journeys   | journeys   |
      | load       | load       |
      | smoke      | smoke      |
      | quick      | quick      |
      | long       | long       |
      | exhaustive | exhaustive |
      | default    | default    |

  @id-window-regressions-follow-their-current-native-crate-owners
  @level-quick
  @mode-conformance
  Scenario: Window regressions follow their current native crate owners
    Given the vector shared://🎛️dispatch/🔣️.json and the dashboard terminal and UI TUI crates that own the window tests
    When the developer selects windows with native test arguments
    Then the terminal owner receives the dashboard docking filter
    And all current UI TUI and law owners run without the removed facade feature or namespace filter
    And every selected package name matches its authored Cargo manifest
    And all ten TUI packages use their authored framework workspace and native features
    And the actual repository test wrapper prepares and invokes each owning workspace explicitly
    And the terminal manifest has one current core dependency
    And a failed window precheck prevents native tests from starting

  @id-unit-selection-needs-no-installed-dashboard
  @level-quick
  @mode-conformance
  Scenario: Unit selection needs no installed dashboard
    Given the vector shared://🎛️dispatch/🔣️.json and the current dashboard native crate owners
    When the developer selects unit with a level and native test arguments
    Then those owners receive the original invocation and native test arguments
    And no installed executable or Bun prerequisite is requested

  @id-borrowed-immutable-observations-run-the-current-carved-native-owner
  @level-quick
  @mode-conformance
  Scenario: Borrowed immutable observations run the current carved native owner
    Given the vector shared://🎛️dispatch/🔣️.json with the exact persistent package manifest, library and declared Rust law
    When the advertised source or native observation control is selected
    Then source runs only its independent oracle
    And native awaits that oracle then the exact owned persistent law with one Original
    And no unselected features or aggregate value law are requested

  @id-every-carved-value-law-uses-its-real-native-test-owner
  @level-quick
  @mode-conformance
  Scenario: Every carved value law uses its real native test owner
    Given the vector shared://🎛️dispatch/🔣️.json with the current exact owner manifest, library and fully qualified law declaration
    When a dashboard value source or native control executes its actual Script class
    Then both independent TypeScript compilers agree on the selected groups
    And native preparation uses the authored six-hour fallback capped by Original
    And every native law remains awaited under that same Original
    And immutable root clone laws split across facade and companion owners
    And original retirement demand is mounted by the current companion integration owner

  @id-dispatch-source-laws-run-without-native-installation
  @level-quick
  @mode-conformance
  Scenario: Dispatch Source laws run without native installation
    Given the vector shared://🎛️dispatch/🔣️.json with the declared dispatch Source target and the received Original
    When the owner selects dispatch
    Then the actual owned test port runs the dispatch law file
    And the owner awaits its completion before returning
    And no native installation or test process is selected

  @id-human-help-names-only-the-canonical-dashboard-entry
  @level-quick
  @mode-conformance
  Scenario: Human help names only the canonical dashboard entry
    Given the human usage vector and the shared human invocation prefix and exact interactive header
    When native usage and keyboard help are rendered
    Then every public dashboard verb uses repo dashboard
    And obsolete semio and repeated dashboard prefixes are not advertised
    And English and German keyboard help share the same canonical command header

  @id-static-source-audits-retain-their-actual-assets
  @level-quick
  @mode-conformance
  Scenario: Static Source audits retain their actual assets without native compiler embedding
    Given the vector shared://🎛️dispatch/🔣️.json with the exact production source paths for incremental rendering and localized labels
    When the Source control checks each forbidden literal and the neutral positive and negative samples
    Then its result agrees with the independent SQLite text oracle
    And native tests retain the unchanged-screen and incremental rendering behavior checks

  @id-an-existing-law-file-must-be-mounted-by-its-selected-library
  @level-quick
  @mode-conformance
  Scenario: An existing law file must actually be mounted by its selected library
    Given the vector shared://🎛️dispatch/🔣️.json and a law file that exists outside the library explicit module graph
    Then source dispatch refuses the absent mount
    And a retirement loan fixture resolves from its real manifest to the exact loan domain

  @id-installed-journeys-and-load-retain-their-exact-runtime-entries
  @level-quick
  @mode-conformance
  Scenario: Installed journeys and load retain their exact runtime entries
    Given the vector shared://🎛️dispatch/🔣️.json with the installed battle routes and their project targets
    When the installed battle dispatcher runs each route under one received invocation
    Then each route runs its declared runtime module and exact native test selection
    And each target forwards no arguments, caches nothing and depends on the compile orchestration

  @id-static-feature-proofs-match-the-actual-behavioural-test-names
  @level-quick
  @mode-conformance
  Scenario: Static feature proofs match the actual behavioural test names
    Given the vector shared://📜️source-proofs/🔣️.json with the window features and their native test names
    When the scenario names and the native test names are read from their actual sources
    Then every feature scenario is proved by named native tests that exist
    And an independent SQLite reader agrees on the scenario names and the test names

  @id-dashboard-source-stays-silent-about-the-terminal
  @level-quick
  @mode-conformance
  Scenario: Dashboard source stays silent about the terminal
    Given the vector shared://📜️source-proofs/🔣️.json with the silent sources and the forbidden tokens
    When the sources are read
    Then no silent source contains a forbidden token
    And an independent SQLite reader agrees
