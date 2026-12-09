@capability-repo-launcher-language-contract
@oracle-launcher-python-language-reference
@comparison-ordered-json-v1
Feature: No language is assumed
  The launcher assumes no language: the flag, the explicit variable, the preference list, the locale
  variables and the operating system list are read in that order, and without a choice the command is
  refused in every offered language. The shared fixture of the TypeScript resolver states every row, and
  an independent Python reading of the same protocol document resolves them again.

  @id-rows-resolve-or-refuse-as-the-reference-does
  @level-fundamental
  @mode-differential
  Scenario: Every row of the shared language fixture resolves or is refused as the reference does
    Given the shared language fixture of the TypeScript resolver
    When the launcher chooses a language
    Then every row resolves or is refused exactly as the Python reference does

  @id-refusal-names-every-way-to-choose-in-every-language
  @level-fundamental
  @mode-error
  Scenario: A refusal names every way to choose in every offered language
    Given the refused rows of the shared language fixture
    When the launcher words each refusal
    Then there is one line per offered language, and each names the cause and the ways to choose in that language

  @id-subtags-agree-with-the-reference
  @level-quick
  @mode-differential
  Scenario: Locale values reduce to the same language subtag as in the reference
    Given the tags and neutral values of the shared language fixture
    When the launcher reduces each value to its language subtag
    Then every tag gives its language and every neutral value gives none

  @id-flag-reader-stops-at-the-separator
  @level-quick
  @mode-conformance
  Scenario: The flag reader stops at the separator and keeps the last value
    Given arguments with a language flag before and after the separator
    When the launcher reads the flag
    Then only the flags before the separator count and the last of them wins

  @id-system-pattern-parses-the-macos-output
  @level-quick
  @mode-conformance
  Scenario: The macOS command output is parsed by the pattern of the protocol
    Given the output of the macOS preference command
    When the pattern of the protocol reads it
    Then every language tag of the list is found in order
