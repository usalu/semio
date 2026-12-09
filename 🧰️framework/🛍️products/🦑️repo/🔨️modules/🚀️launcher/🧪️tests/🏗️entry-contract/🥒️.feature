@capability-repo-launcher-entry-contract
@no-oracle-repo-launcher-entry-process
@comparison-ordered-json-v1
Feature: The implementation starts through the runtime unchanged
  The launcher hands the process over to the pinned runtime with the script, the entry prefix and the
  arguments of the caller unchanged. The runtime and the launcher directories lead the PATH of the child,
  a provisioned start prints nothing but the line of its run, and a missing language refuses before
  anything is downloaded.

  @id-build-route-starts-the-pinned-runtime
  @level-fundamental
  @mode-conformance
  Scenario: A build route starts the pinned runtime with the build script, its prefix and the unchanged arguments
    Given a provisioned runtime
    When the launcher runs a build route
    Then the runtime receives the script, the entry prefix and the unchanged arguments
    And the runtime and launcher directories lead the PATH
    And a provisioned start prints only the line of its run, and the child receives that run

  @id-script-route-maps-neutral-options
  @level-fundamental
  @mode-conformance
  Scenario: A script route maps the neutral options to the runtime flags and keeps the arguments of the script
    Given a provisioned runtime
    When the launcher runs a script route with watch and cwd options
    Then the runtime receives its own flags before the script and the script keeps its arguments

  @id-refusals-end-with-their-own-text
  @level-quick
  @mode-error
  Scenario: An unknown entry and an unknown runtime each end with their own text and no start
    Given a provisioned runtime and a selected language
    When the launcher is asked for an unknown entry or an unknown runtime
    Then it ends with exit code 2, names the problem in the chosen language and starts nothing

  @id-no-language-refuses-before-download
  @level-fundamental
  @mode-error
  Scenario: Without a runtime and without a language the launcher refuses in every language before it downloads
    Given no provisioned runtime and no language
    When the launcher runs a build route
    Then it ends with exit code 2 and starts nothing
    And the refusal names the choice in English and in German

  @id-child-exit-code-passes-through
  @level-fundamental
  @mode-conformance
  Scenario: A child that settles with an exit code passes it through
    Given a provisioned runtime whose child ends with exit code 7
    When the launcher runs a build route
    Then the exit code of the launcher is 7

  @id-child-environment-prepends-the-path
  @level-quick
  @mode-conformance
  Scenario: The environment of the child keeps every variable, replaces only the declared ones and prepends the PATH
    Given the PATH vectors shared://🏗️entry-contract/🔣️.json
    When the launcher builds the environment of the child for each vector
    Then each environment equals the stated one on a platform with the colon as path separator

  @id-host-graph-build-route-keeps-opaque-arguments
  @level-quick
  @mode-error
  Scenario: A build targets the host graph owner and accepts opaque task arguments after the separator
    Given a provisioned runtime
    When a build carries a service option before or after the task, or after the separator
    Then only the option after the separator is accepted as an opaque argument and every other one is refused with exit code 2

  @id-build-entry-version-is-answered-by-the-launcher
  @level-quick
  @mode-conformance
  Scenario: A script route of the build entry with its prefix and a version flag is answered by the launcher itself
    Given a provisioned runtime and a selected language
    When bun repo with --version or -V runs the build entry as a script
    Then the launcher answers in the selected language and starts nothing
    And any other script and any other flag still start the runtime
