@capability-staffage-browser-externalized
@oracle-vite-staffage-browser-externalized
@comparison-ordered-json-v1
Feature: A release build fails when browser code reaches a Node built-in module
  Vite answers an import of a Node built-in module from browser code with an empty stand-in and only prints a warning; the page then throws when it first uses the stand-in. The release build of the site therefore collects those warnings and fails at the end of the build, naming every module and the file that imports it.

  THE REFERENCE is Vite itself: its own warning of the same build, read from its logger, names the module and the importer; the failure of the guarded build must name exactly the same pairs.

  @id-reached
  @level-quick
  @mode-differential
  Scenario: A build whose entry imports Node built-in modules fails naming each module and importer
    Given an entry that imports "node:crypto" and "node:fs/promises"
    When it is bundled for the browser with the guard and, as the reference, without it
    Then the guarded build fails naming the same modules and importers as the warnings of the reference build

  @id-clean
  @level-quick
  @mode-differential
  Scenario: A build without Node built-in modules passes and Vite warns of nothing
    Given an entry that imports only a local module
    When it is bundled for the browser with the guard and, as the reference, without it
    Then the guarded build succeeds and names no module
