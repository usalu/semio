@capability-repo-launcher-runtime-pin-contract
@oracle-python-stdlib-launcher-runtime-pin
@comparison-ordered-json-v1
Feature: Any Bun on the machine runs the repository as the pinned Bun
  The launcher registry pins one Bun per host. The TypeScript guard that bunfig.toml preloads and the
  Go launcher read that one registry the same way: the pinned archive, the install that counts, the
  user cache and, for the guard, the decision table, the command-line readers and the process
  behaviour. An independent Python implementation (standard library only) derives every expectation
  from the same inputs in shared://📌️runtime-pin-contract/🔣️.json

  @id-pinned-archive-per-host
  @level-fundamental
  @mode-differential
  Scenario: The pinned archive of every host is the one the fixture names
    Given the registry and the select rows of shared://📌️runtime-pin-contract/🔣️.json
    When the implementation selects the distribution of every platform, architecture and C library
    Then it answers the archive of the row, or nothing for an unknown host

  @id-verified-install-location
  @level-fundamental
  @mode-differential
  @implementation-typescript
  Scenario: An install counts only when its receipt names the pinned archive
    Given installs in the tools partition and in the user cache with and without receipt, executable bit and matching size from shared://📌️runtime-pin-contract/🔣️.json
    When the guard locates the pinned Bun for every host of the registry
    Then the tools partition is preferred, an install whose receipt names another archive is ignored and an unsupported host is refused

  @id-host-install-location
  @level-fundamental
  @mode-differential
  @implementation-go
  Scenario: The Go launcher finds the same verified install on its own host
    Given the locate rows of shared://📌️runtime-pin-contract/🔣️.json that name the platform of this host
    When the launcher locates the pinned Bun
    Then it answers the origin the rows name

  @id-user-cache-directory
  @level-fundamental
  @mode-differential
  @implementation-typescript
  Scenario: The user cache is the operating system's cache directory unless the registry's variable names one
    Given the cache rows of shared://📌️runtime-pin-contract/🔣️.json
    When the guard names the user cache
    Then it answers the directory of the row

  @id-host-user-cache-directory
  @level-fundamental
  @mode-differential
  @implementation-go
  Scenario: The Go launcher names the same user cache on its own host
    Given the cache rows of shared://📌️runtime-pin-contract/🔣️.json that name the platform of this host
    When the launcher names the user store of an archive
    Then it answers the directory of the row below the registry's cache path, or refuses when the row names none

  @id-guard-decision-table
  @level-fundamental
  @mode-differential
  @implementation-typescript
  Scenario: Every combination of running version, mode, command line, install, launcher and depth decides as the table says
    Given the 64 decision rows of shared://📌️runtime-pin-contract/🔣️.json
    When the guard decides each row
    Then it proceeds, re-executes, delegates or refuses exactly as the row says

  @id-command-line-readers
  @level-fundamental
  @mode-differential
  @implementation-typescript
  Scenario: Windows command lines, macOS process arguments and Linux command lines split into the arguments they were made of
    Given the split, procargs and cmdline rows of shared://📌️runtime-pin-contract/🔣️.json
    When the guard reads each line, process argument block and command-line block
    Then it answers the arguments they were made of and refuses a block too short to read

  @id-pinned-bun-reruns-command-line
  @level-quick
  @mode-conformance
  @implementation-typescript
  @platform-linux-x64
  @platform-linux-arm64
  @platform-darwin-x64
  @platform-darwin-arm64
  Scenario: A different Bun re-runs the exact command line under the provisioned pinned Bun
    Given a provisioned pinned Bun that records its arguments and exits with 7
    When another Bun starts the test runner with an argument that contains a space
    Then the pinned Bun receives every argument unchanged with the guard marker and the pin leading the PATH
    And the exit code of the pinned Bun is the exit code of the start and nothing is printed

  @id-unreadable-command-line-reruns-script
  @level-quick
  @mode-conformance
  @implementation-typescript
  @platform-linux-x64
  @platform-linux-arm64
  @platform-darwin-x64
  @platform-darwin-arm64
  Scenario: A script start re-runs under the pinned Bun with its own arguments when the command line is unreadable
    Given a provisioned pinned Bun and a start whose command line cannot be read
    When another Bun starts a script
    Then the pinned Bun receives the script and its arguments and the start exits with its exit code

  @id-launcher-gets-the-route
  @level-quick
  @mode-conformance
  @implementation-typescript
  @platform-linux-x64
  @platform-linux-arm64
  @platform-darwin-x64
  @platform-darwin-arm64
  Scenario: Without a provisioned Bun the repo launcher gets the script as a script route and the tests through tools exec
    Given no provisioned pinned Bun and a launcher that records its arguments and exits with 3
    When another Bun starts a script and the test runner
    Then the launcher receives the script route and the tools exec route with the unchanged arguments

  @id-guard-refusals
  @level-quick
  @mode-error
  @implementation-typescript
  Scenario: The guard refuses in the chosen language, or in every language when none is chosen, and exits with 2
    Given an unreadable test command line, a missing install without a language and a start that already ran under the guard
    When the guard decides without a launcher
    Then it exits with 2 and names the install command, the missing runtime or the loop in the chosen language or in every language

  @id-pinned-bun-passes
  @level-quick
  @mode-conformance
  @implementation-typescript
  Scenario: The pinned Bun itself passes the guard without reading a command line
    Given a running version that equals the pin
    When the guard runs
    Then it neither exits nor prints and never reads the command line

  @id-pinned-process-probes-nothing
  @level-quick
  @mode-conformance
  @implementation-typescript
  Scenario: The already pinned process performs no replacement executable probes
    Given a registry whose pin is the running version
    When the guard runs with probes that fail when called
    Then it proceeds

  @id-selected-checkout-registry
  @level-quick
  @mode-conformance
  @implementation-typescript
  Scenario: The selected checkout supplies the guard's runtime registry
    Given a checkout with a renamed runtime selector and a nested working directory
    When the guard is preloaded from another physical checkout and the selected checkout is supplied by either selector variable
    Then the guard reads the selected checkout's registry and accepts its pinned running version

  @id-registry-pins-package-bun
  @level-fundamental
  @mode-conformance
  @implementation-typescript
  Scenario: The real registry pins the Bun of package.json and every guard text exists in every language
    Given the launcher registry and package.json
    When the pinned version and the guard texts are read
    Then the pinned version is the packageManager Bun and every guard text carries the same placeholders in every language

  @id-bunfig-preloads-guard
  @level-fundamental
  @mode-conformance
  @implementation-typescript
  Scenario: bunfig.toml preloads the guard for scripts and for the test runner
    Given the bunfig.toml of the checkout
    When its preload lists are read
    Then the guard leads the script preload and the test preload and every preload file exists

  @id-launcher-and-guard-agree
  @level-quick
  @mode-conformance
  @implementation-typescript
  Scenario: The Go launcher and the guard agree on where the provisioned Bun of this host is
    Given the launcher on the PATH and a provisioned pinned Bun
    When repo reports its version
    Then the reported runtime path is the path the guard locates

  @id-other-bun-runs-as-pinned
  @level-long
  @mode-conformance
  @implementation-typescript
  @platform-linux-x64
  @platform-linux-arm64
  @platform-darwin-x64
  @platform-darwin-arm64
  Scenario: A different Bun on the PATH started in the checkout runs the script and the tests as the pinned Bun
    Given a Bun on the PATH other than the running one
    When it runs a script and the test runner in the checkout
    Then both run as the pinned Bun
