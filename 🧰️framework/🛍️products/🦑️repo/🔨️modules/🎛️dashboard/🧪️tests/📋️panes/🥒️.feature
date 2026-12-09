@capability-dashboard-panes
@no-oracle-dashboard-panes-view
@comparison-ordered-json-v1
Feature: Lists, help and usage are generated from the keymap and the catalogue
  The tasks list, the footer, the usage text and the confirmation have no key or hint of their own:
  they are generated from the effective keymap and the catalogue, and the launcher works from a registry
  that discovery fills in the background.
  The decision `dashboard-panes-view` states why no library is compared: no terminal multiplexer or
  third-party menu library draws these panes from this keymap and catalogue, so every scenario is a
  conformance scenario whose subject drives the real dashboard view and throws when a fact differs.

  @id-tasks-list-keeps-selection
  @level-fundamental
  @mode-conformance
  Scenario: The tasks list keeps its selection on the same task and shows status per row
    Given tasks that start, end and arrive while the list is open
    When the list is shown again
    Then the selection stays on the same task and each row shows its status

  @id-usage-text-follows-keymap
  @level-fundamental
  @mode-conformance
  Scenario: The usage text is generated from the keymap in both languages
    Given the preferences language en and language de
    When the usage text is generated
    Then it lists the keys of the keymap in that language

  @id-hints-fit-eighty-columns
  @level-fundamental
  @mode-conformance
  Scenario: Hints fit whole at eighty columns in both languages
    Given a terminal of eighty columns and the languages en and de
    When the footer shows its hints, armed and idle
    Then each hint is shown whole and none is cut

  @id-confirmation-by-mouse
  @level-fundamental
  @mode-conformance
  Scenario: Confirmation is operable with the mouse
    Given a mutating command awaiting confirmation
    When the developer clicks a preview row
    Then no command starts
    When the developer clicks the visible start action
    Then the confirmed command starts once

  @id-repaint-is-incremental
  @level-fundamental
  @mode-conformance
  Scenario: Repainting is incremental and follows typing
    Given a dashboard that painted its first screen
    When nothing changes and then the developer types
    Then an unchanged screen paints nothing and typing paints only the changed cells

  @id-right-button-menu
  @level-fundamental
  @mode-conformance
  Scenario: The right button opens a context menu whose rows act on the window
    Given a window that lists a running task
    When the developer presses the right button on it
    Then a menu opens, escape closes it and its second row toggles the terminal input

  @id-discovery-does-not-block
  @level-fundamental
  @mode-conformance
  Scenario: Discovery does not block interaction
    Given the workspace vectors shared://🎮️registry/🏗️workspace.json
    When the dashboard discovers the commands in the background
    Then the known commands are published first, the result of the walk follows and a cancelled discovery returns nothing

  @id-preferences-preselect-parameters
  @level-fundamental
  @mode-conformance
  Scenario: Preferences pre-select what a command offers
    Given the launcher vectors shared://🔎️launcher/🔣️.json and the preferences language de and renderer wgpu-wasm
    When the launch defaults of a command are asked
    Then only the parameters the command offers are pre-selected
