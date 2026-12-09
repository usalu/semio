@capability-dashboard-preferences
@oracle-dashboard-ajv-preferences
@comparison-ordered-json-v1
Feature: Opinionated Optional Dashboard Preferences
  Preferences are events: workspace-shared and local journals of validated changes that fold over opinionated
  defaults, then the environment and the explicit arguments. The language is never defaulted; it is chosen.

  THE REFERENCE is Ajv (the preference schema), an independent journal writer and reader written in TypeScript
  from the schema, and an independent language resolver written from the shared language protocol. The subject is
  the preferences crate of the dashboard and its language chooser. The vectors are committed data shared with the
  Rust unit tests: shared://⚙️preferences/🔣️.json and shared://🌐️language/🔣️.json (both).

  @id-starting-without-preferences
  @level-fundamental
  @mode-differential
  Scenario: Starting without preferences
    Given no workspace, local, environment or argument overrides and the shared defaults shared://⚙️preferences/🔣️.json
    When the native dashboard starts
    Then a supported system language shows task controls immediately with dark appearance
    And an unresolved language shows an unselected English and Deutsch choice before task controls
    And native terminology, React, tabbed output and the Ctrl B prefix key remain customizable

  @id-layered-preferences
  @level-fundamental
  @mode-differential
  Scenario: Resolving layered preferences
    Given the shared preference vectors shared://⚙️preferences/🔣️.json
    When workspace events, local events, environment and arguments are applied in order
    Then the effective preferences equal the vector expectations
    And invalid, unknown and empty changes are rejected

  @id-customization-survives-reopening
  @level-fundamental
  @mode-differential
  Scenario: Customization survives reopening
    Given a local preference journal
    When a preference change command commits an event
    Then a new view replays that event with the same preferences
    And concurrent writers commit consecutive revisions

  @id-prefix-and-bindings-by-events
  @level-fundamental
  @mode-differential
  Scenario: The prefix key and single bindings are customized by events
    Given a workspace journal that sets the prefix key and rebinds one action
    And a local journal that rebinds the same action again and another one
    When the preferences are replayed workspace first and local second
    Then the later layer wins per binding and the other bindings stay
    And a prefix that only types, a binding without keys or an unknown binding is rejected before it is published

  @id-language-chain
  @level-fundamental
  @mode-differential
  Scenario: The language resolves from explicit choices or system settings and otherwise requires a choice
    Given the language chain declared as data and no hard-coded default language shared://🌐️language/🔣️.json
    When a stored choice, an environment override, a system locale and no locale at all are resolved in turn
    Then a stored choice beats the system and the override beats the stored choice
    And missing or unsupported system locales require an explicit choice
    And Enter without a selection stays in the chooser
    And cancellation publishes no preference event
    And a compacted journal never freezes a language the journal did not choose
