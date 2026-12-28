Feature: The archive starts without assuming a language
  Scenario: No language is known
    Given an empty store and a browser that names no language
    When the archive is mounted on a root element
    Then a main landmark appears
    And it carries one heading in English and one in German, each marked with its language
    And the catalog begins loading after a language is selected

  Scenario: The archive opens a direct asset link
    Given the browser names an archive language
    When the archive starts on an asset address
    Then it warms that asset without waiting for pointer or keyboard intent

  Scenario: Playground code warms before its pane opens
    Given the archive overview
    When the playground module is warmed on intent
    Then its pane remains unopened
    And navigating directly to the plan opens the playable workspace

  Scenario: A phone opens the archive overview on a constrained connection
    Given the phone opens the overview
    Then the desktop frieze runtime and catalog routes are absent from its startup transfer
    When the reader opens a category
    Then the catalog route loads without loading the desktop frieze
    And Data Saver keeps that request deferred until the reader opens the category

  Scenario: Bundled phone overview starts from category summaries
    Given a phone opens the bundled overview in German
    When the overview first appears
    Then the authored category links are available in German without loading the full manifest
    When the reader focuses a category link
    Then the manifest starts loading on navigation intent

  Scenario: Custom catalog categories are authoritative
    Given a phone opens an overview backed by a custom catalog
    When the manifest has not arrived
    Then no category link is inferred from the bundled catalog
    When its manifest arrives
    Then only its categories are offered

  Scenario: Direct bundled asset startup
    Given a direct asset address names its category and asset
    When the archive starts loading the full manifest
    Then its bundled document begins warming independently of the manifest
    And a canceled startup does not publish an asset row
