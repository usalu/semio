@capability-dashboard-labels
@oracle-dashboard-python-catalogue
@comparison-ordered-json-v1
Feature: Every text of the dashboard is in the language of the developer
  The catalogue states each text in English and German, compile-checked. Identifiers such as command
  ids, parameter values and key names are data and stay verbatim.

  THE REFERENCE is the Python standard library: string.Formatter reads the placeholders of every text and fills
  them, unicodedata measures the cells of a caption, and the oracle reads the catalogue straight from the Rust
  source of the labels crate and the keymap straight from its shipped JSON. The subject is the compiled catalogue
  and the caption fitting of the dashboard labels crate. The fitted caption of the last scenario has no second
  implementation to compare: its reference states the readable parts a fitted caption must keep.

  @id-labels-complete
  @level-fundamental
  @mode-differential
  Scenario: Every label is complete in every language with the same placeholders
    Given the catalogue
    When each label is read in English and in German
    Then none is empty and both name the same placeholders

  @id-actions-have-text
  @level-fundamental
  @mode-differential
  Scenario: Every keymap action has a text in every language
    Given the shipped keymap
    When the text of each action id is looked up in English and in German
    Then every action id has a text in both languages

  @id-catalogue-follows-language
  @level-fundamental
  @mode-differential
  Scenario: The catalogue follows the chosen language
    Given the preference language en and the preference language de
    When the catalogue is read for each of them
    Then the texts are those of that language

  @id-no-hard-coded-text
  @level-fundamental
  @mode-differential
  Scenario: No visible text is hard-coded outside the catalogue
    Given the sources of the native view
    When they are scanned for texts that reach the screen
    Then every one of them comes from the catalogue

  @id-command-line-follows-preference
  @level-fundamental
  @mode-differential
  Scenario: The messages of the command line follow the preference
    Given a workspace without a stored preference
    When the language is chosen by an explicit flag
    Then the usage, status and failure messages of the daemon command are those of that language

  @id-caption-keeps-state
  @level-fundamental
  @mode-differential
  Scenario: A document caption keeps its state and position when the path is long
    Given a document whose path is longer than its caption
    When the caption is fitted into a narrower width
    Then the path gives way in its middle and the state and the position stay readable
