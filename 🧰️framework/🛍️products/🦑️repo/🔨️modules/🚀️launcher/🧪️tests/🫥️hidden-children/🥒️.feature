@capability-repo-launcher-hidden-children
@no-oracle-launcher-hidden-children
@comparison-ordered-json-v1
Feature: Background children of the launcher open no console window on Windows
  A helper whose output the launcher captures must not flash a terminal when the launcher itself
  runs windowless, so Windows starts it with CREATE_NO_WINDOW and a hidden window while Unix
  leaves it unchanged. The flag value of the Win32 documentation is frozen in
  shared://🫥️hidden-children/🔣️.json and a runtime that shares the console of an interactive
  launcher is never detached from it.

  @id-captured-helper-is-hidden
  @level-fundamental
  @mode-conformance
  Scenario: A captured helper is hidden on Windows and untouched on Unix
    Given a helper command and the frozen flag value of shared://🫥️hidden-children/🔣️.json
    When the launcher prepares it as a captured helper
    Then Windows starts it with CREATE_NO_WINDOW and a hidden window
    And Unix leaves its attributes at their defaults

  @id-shared-console-is-kept
  @level-fundamental
  @mode-conformance
  Scenario: A runtime that shares the console of an interactive launcher keeps it
    Given a launcher that may own a console window
    When it prepares the runtime as a child that shares the console
    Then the runtime is either left attached to that console or, when the launcher owns none, started hidden
    And Unix never changes it
