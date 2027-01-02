Feature: Discoverable scrolling
  Scenario: A pane acquires and loses overflow
    Given a pane inside a panel
    When its contents grow wider or taller than the viewport
    Then the reader can see and operate a scrollbar
    And repeated measurements preserve its keyboard focus marker without writing it again
    And operating the scrollbar, focusing the pane or scrolling the content emphasizes that panel
    When the content fits again
    Then the scrollbar and emphasis disappear
  Scenario: One scrollbar per overflowing axis
    Given a host that paints native scrollbars over its content
    When a pane supplies a persistent thumb for that axis
    Then the native thumb and track are transparent and the pane remains scrollable by keyboard, wheel or touch
