Feature: Placements move by keyboard and pointer, and every edit is announced and undoable

  Scenario: An asset is placed from the list
    Given the playground is empty and the catalog has one ready asset
    Then the page says nothing is placed yet
    When the reader presses the asset's place button
    Then one placement exists and a polite status announces it

  Scenario Outline: A focused placement moves by the stated step
    Given a placement at x metres
    When the reader presses <keys>
    Then it moves by <delta> metres and stays between 0 and the ground length

    Examples:
      | keys        | delta |
      | Right       | 0.1   |
      | Shift+Right | 1     |
      | Alt+Left    | -0.01 |
      | Home        | to 0  |

  Scenario: Duplicate, remove and undo
    Given a placement
    When the reader presses D
    Then there are two placements
    When the reader presses Delete on the copy and then chooses Undo
    Then there are two placements again, and Redo makes it one

  Scenario: Dragging snaps to 0.05 m
    Given a placement at 3.00 m and one metre on screen is 40 pixels
    When the pointer moves 21 pixels to the right and is released
    Then the placement is at 3.50 m rounded to the 0.05 m grid, i.e. 3.50 m
    And the figure squashes and hops once unless motion is reduced or playful reactions are off

  Scenario: The composition is kept
    Given placements exist
    When the page is mounted again
    Then the same placements are shown, in the reader's language

  Scenario: Pinching across a placement leaves it draggable
    Given a house has been placed on the floor plan
    When two fingers pinch over its footprint before the first finger has moved
    Then the plan zooms without moving the house
    And dragging the house immediately afterwards changes its position

  Scenario: Context actions and selection are visible
    Given a placement in the plan
    When the reader opens its context menu
    Then the placement is visibly selected and can be duplicated or removed
    And the same actions are available from the selected placement controls

  Scenario: Remove a waypoint from its context menu
    Given a placement with a waypoint on the plan
    When the reader opens the waypoint actions and removes it
    Then the waypoint disappears from the route

  Scenario: Archive asset actions are available to touch and keyboard
    Given an archive asset card
    When the reader opens its actions button and favorites the asset
    Then the favorite state is saved
    When the reader opens the context menu with the keyboard
    Then the asset can be opened or removed from favorites

  Scenario: Spatial selections and hover follow their moving placements
    Given a placement is visible in the spatial playground
    When the reader points to or selects it
    Then a marker identifies its projected ground position
    And the selected marker follows the timeline and camera
  Scenario: Touch actions for a selected placement and waypoint
    Given a placement is selected on the plan
    When the reader opens its visible actions button
    Then placement actions are available without a context-menu gesture
    When the reader selects a waypoint
    Then its visible actions button offers waypoint removal
  Scenario: Touch actions in 3D
    Given a placement is selected in the 3D view
    When the reader opens the visible actions button
    Then the same placement actions are available
