Feature: Drawing previews reports its progress and can be cancelled
  Scenario: The count follows the previews as they are drawn
    Given three previews are waiting to be drawn
    When two of them are drawn
    Then the progress reads 2 of 3 and one preview is still waiting
    When the third is drawn
    Then nothing is waiting and the next batch starts counting from zero

  Scenario: A preview that leaves before it is drawn is not counted
    Given three previews are waiting to be drawn
    When one of them is removed from the page
    Then the progress reads 0 of 2

  Scenario: Cancelling holds every waiting preview and trying again resumes them
    Given three previews are waiting to be drawn and one is drawn
    When the reader cancels
    Then every waiting preview is held and the progress is marked held
    When the reader tries again
    Then every held preview is resumed and the progress is no longer held

  Scenario: A preview that appears while drawing is held waits for the retry
    Given the reader cancelled the drawing of waiting previews
    When another preview appears
    Then it is held at once
