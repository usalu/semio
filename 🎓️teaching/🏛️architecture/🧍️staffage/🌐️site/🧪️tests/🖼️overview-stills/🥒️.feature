Feature: External overview stills
  Scenario: Desktop and phone still sheets
    Given the authored catalog
    When the overview still sheets are generated
    Then every category has compact and wide desktop symbols and a compact phone symbol
    And the hero and all three viewpoint inks are present on desktop
    And phone includes only elevation ink referenced by its compact symbols
    And the separately embedded span metadata describes the same figures
    And both sheets are valid standalone SVG documents that inherit currentColor
