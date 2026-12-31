Feature: The title of a page names the page

  Scenario Outline: The catalog's own titles come first and the archive last
    Given the catalog manifest
    When the address <address> is open in <language>
    Then the document title is "<title>"

    Examples:
      | address                        | language | title                                                                                  |
      | #/                             | en       | Overview · Architectural Staffage Archive                                              |
      | #/houses                       | en       | Single-Family Houses · Architectural Staffage Archive                                  |
      | #/houses                       | de       | Einfamilienhäuser · Archiv architektonischer Staffage                                  |
      | #/houses/street-court-house    | en       | Street House with Rooftop Court · Single-Family Houses · Architectural Staffage Archive |
      | #/houses/street-court-house    | de       | Stadthaus mit Dachsportfeld · Einfamilienhäuser · Archiv architektonischer Staffage    |
      | #/collections/street-life      | de       | Stadtleben · Sammlungen · Archiv architektonischer Staffage                            |
      | #/houses/no-such-house         | en       | Asset · Single-Family Houses · Architectural Staffage Archive                          |

  Scenario: The mounted archive follows its address
    Given the archive is mounted on a root element
    When the address changes from a category to an asset
    Then the title a browser reports changes to the name of the asset

  Scenario: The season and the language compose one title
    Given a plant page with a place and a day
    When the reader switches the language
    Then the whole title, season first, is in the new language and nothing of the old one remains
