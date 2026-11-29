Feature: Discoverable scrolling
  Scenario: A pane acquires and loses overflow
    Given a pane inside a panel
    When its contents grow wider or taller than the viewport
    Then the reader can see and operate a scrollbar
    And operating the scrollbar, focusing the pane or scrolling the content emphasizes that panel
    When the content fits again
    Then the scrollbar and emphasis disappear
