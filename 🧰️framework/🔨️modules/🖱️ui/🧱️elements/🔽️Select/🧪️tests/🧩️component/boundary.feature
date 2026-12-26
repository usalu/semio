Feature: Select shared-boundary placement
  Scenario: A chord with Control or Meta passes a focused collapsed combobox
    Given a focused collapsed combobox
    When the user presses Enter, Space or Arrow Down with Control or Meta
    Then the listbox stays closed
    And the key is not consumed

  Scenario: The first visible listbox takes keyboard focus
    Given a focused collapsed combobox with a selected option
    When the user opens it with Enter
    Then focus reaches the listbox after placement makes it visible
    And Arrow Down and Enter commit the next option once
    And focus returns to the combobox

  Scenario: A window-contained listbox opens flush
    Given a combobox inside a window frame
    When its listbox opens with no explicit side offset
    Then the listbox meets the trigger with zero gap
    And both painted rectangles register all physical edges
    And the listbox remains in its shell portal

  Scenario: Detached and explicitly offset listboxes preserve spacing
    Given a standalone combobox or an explicit side offset
    When the listbox opens or flips to fit the viewport
    Then its measured placement preserves the requested gap
    And no extra translation moves it outside those bounds

  Scenario: A row fill leaves its shared divider visible
    Given an open listbox with the second option selected
    Then one neutral hairline separates the first and second rows
    And the selection colour covers the second row beneath the hairline
