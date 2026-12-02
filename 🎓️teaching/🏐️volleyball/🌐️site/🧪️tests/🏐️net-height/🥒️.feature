Feature: A chosen net height follows a shared or restored match
  Scenario Outline: A ball crossing between the two nets
    Given a <net> net with height <height> metres
    And a ball crosses at 2.45 metres with radius 0.10504226244065093 metres
    When its setup is shared, stored and restored
    Then the match uses the same net height
    And the crossing result is <result>

    Examples:
      | net   | height | result |
      | men   | 2.43   | net    |
      | women | 2.24   | over   |
