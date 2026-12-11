@capability-staffage-textless-depiction
@oracle-python-jsonschema-staffage-textless
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: A depiction names a language only when it renders text
  A depiction needs a language only when it renders text: textless options carry none, every view draws without a text item, and text asked of a textless depiction fails instead of falling back on a language.

  THE REFERENCE is python-jsonschema: the subject draws the scenes and hands over the options and the layers it drew; the oracle judges them against schemas that forbid a language, forbid text items and require the dimension text in the decimal format of the language.

  @id-textless-options
  @level-quick
  @mode-differential
  Scenario: Textless options carry no language and switch off every text annotation
    Given depiction options for a cast of figures, which render no text
    Then the options carry no language and switch off every text annotation and the free-body inset

  @id-views-without-text
  @level-quick
  @mode-differential
  Scenario: Every view draws without a text item
    Given the standing figure at 1:50 and each of the seven views
    When the figure is drawn textless
    Then no scene contains a text item and every scene draws something

  @id-all-views-at-once
  @level-quick
  @mode-differential
  Scenario: All seven views drawn at once contain no text
    Given the standing figure and textless options without a view
    When all seven views are drawn at once
    Then no scene contains a text item

  @id-forced-text-fails
  @level-quick
  @mode-differential
  Scenario: Forcing a text annotation on without a language fails
    Given textless options with the labels switched on
    When the figure is drawn
    Then it fails with a textless depiction has no language instead of falling back on a language

  @id-type-refusal
  @level-quick
  @mode-differential
  Scenario: The types refuse text annotations and the free-body inset
    Given textless options with labels on, and with the free-body inset on
    When they are assigned to the depiction options type
    Then the compiler refuses both

  @id-textual-language
  @level-quick
  @mode-differential
  Scenario: A textual depiction requires a language and draws text in it
    Given depiction options for English and for German
    When the figure is drawn
    Then its dimension text is formatted in that language

  @id-carries-language
  @level-quick
  @mode-differential
  Scenario: Textual options carry the named language
    Given depiction options for German
    When the language is read
    Then it is de
