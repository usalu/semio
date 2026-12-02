Feature: The built site works on a desktop, a tablet, a phone and a phone held sideways
  Run against the release build (or TEACHING_VOLLEYBALL_URL) in Chromium at 1440 by 900, 820 by 1180, 390 by 844 and 844 by 390. It runs at the long test level.

  Scenario: The site test suites have independent prerequisites
    Given a checkout without a published volleyball site
    When the site tests run at the long level
    Then the site tests run without loading the viewport journeys
    And the browser test suite selects only the viewport journeys

  Scenario Outline: A viewport
    Given a <viewport> browser whose language is German and that stored no choice
    When the site opens
    Then it asks for the language and the document has no language
    When the reader chooses German
    Then every page and a simulator session open without console errors
    And no page scrolls sideways
    And on a touch device every button, link and radio is at least 44 by 44 pixels

    Examples:
      | viewport  |
      | desktop   |
      | phone     |
      | tablet    |
      | landscape |

  Scenario: A match continues from its address
    Given the English-language match setup and no selected net height
    When the learner selects the women's net and taps zone 4 for the setter
    Then the setup places the setter in zone 4
    When the learner starts an indoor match
    Then the point controls wait for the serve contact
    When the learner scrubs to the decision and awards their team the point
    Then the playback continues from that exact moment and offers the next contact
    Then the scoreboard shows one to zero
    And the address records the chosen net and the point
    When the browser denies clipboard access and the learner asks to share
    Then the same address is available to copy manually
    When the learner undoes the point
    Then the scoreboard shows zero to zero
    When the learner opens a different beach match in the same tab
    Then the scoreboard reflects the beach match's recorded point
    When another reader opens the address saved before undo
    Then the scoreboard shows one to zero and the women's net remains selected

  Scenario Outline: A release rally renders in three dimensions
    Given a <discipline> rally link with both views selected
    When the learner opens the link and chooses a language
    Then the 2D board and interactive 3D court render
    And the learner can scrub to the end and switch to the first-person camera
    And the browser records no errors

    Examples:
      | discipline |
      | indoor     |
      | beach      |

  Scenario: A crawler reads the release entry
    When it opens the site's robots file and follows its sitemap address
    Then the sitemap identifies the same public address as the page's canonical link

  Scenario: A rule about the serving team opens serving practice
    Given I have opened the indoor rules in English
    Then the positional fault does not offer a simulator link
    When I follow the simulator link for the serving team rule
    Then the simulator setup has my team serving

  Scenario: Technique lessons open interactive 3D demos
    Given I have opened the underhand serve technique in English
    Then the page presents the underhand serve with a rendered 3D court
    And I can replay the selected technique
    When I open the double swing block and advance to its next contact
    Then its 3D court renders and the contact is identified as the double swing block

  Scenario: The production verification targets the canonical public deployment
    Given the production verification target is invoked
    When the browser journeys start
    Then they use https://volleyball.semio-tech.com/ without building or serving a local artifact
    And the initial response is HTTP 200 over HTTPS at the canonical origin
    And the language selection is visible
    And an unreachable deployment fails the target
