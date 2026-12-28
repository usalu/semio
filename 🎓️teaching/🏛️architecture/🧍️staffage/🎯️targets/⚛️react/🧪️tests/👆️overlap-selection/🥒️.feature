Feature: Selecting overlapping planar placements by touch
  Scenario: A uniquely hit actor uses its intended geometry
    Given two expanded touch targets overlap but only one actor's intended hit geometry contains the touch
    When the reader taps the overlapping point
    Then that actor is selected without opening a chooser

  Scenario: An ambiguous touch offers a choice
    Given two visible placement targets overlap at the touched point
    And neither or both intended actor geometries identify one actor
    When the reader taps the point
    Then a localized chooser lists each actor with its position and full-sized buttons
    When the reader chooses an actor
    Then it is selected and focused without moving either actor

  Scenario: Dragging after choosing an actor
    Given an actor has been selected in an overlap chooser
    When the reader drags that selected actor from the overlap
    Then only that actor and its route move by the dragged delta

  Scenario: A canceled or multi-touch gesture
    Given an ambiguous touch begins
    When it is canceled or a second finger begins a pinch
    Then no chooser opens and no actor moves

  Scenario: Keyboard and context menus remain direct
    Given a focused placement
    When the reader presses Enter or opens its context menu
    Then it is selected or its own actions open without an overlap chooser
