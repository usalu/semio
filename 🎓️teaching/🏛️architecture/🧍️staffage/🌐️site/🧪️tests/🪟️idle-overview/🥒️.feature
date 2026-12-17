@capability-staffage-idle-overview
@oracle-playwright-staffage-idle-overview
@comparison-ordered-json-v1
Feature: An idle desktop overview stays within a memory budget
  The overview of the archive holds seven live figures and the grids of its pages hold many more previews. A live preview replaces its whole drawing on every
  frame, so what a page holds follows what its live previews weigh. Only the previews near the reader are live, together within a weight budget; every other
  preview is a still figure.

  THE REFERENCE is the browser's own observers: Chromium, driven by Playwright, reports the long tasks of the page, the idle callbacks it was given, the number of previews whose drawing the page really replaced and the number of nodes of the document, all independent of the weight the owned preview state declares. An idle page must have idled, must have replaced fewer drawings than it holds previews, and must stay within the node limit of the authored budget (live weight of `PREVIEW_LIVE_BUDGET_POINTS`, one row of distance for a live preview, 400000 DOM nodes).

  @id-english-desktop
  @level-long
  @mode-differential
  Scenario: The English desktop overview idles
    Given the built site in a desktop window that chose English
    When the overview is open and nobody touches it for 40 seconds
    Then at every sample the live previews together weigh no more than the live budget
    And live previews are fewer than the previews on the page and some previews are still
    And every live preview of a card lies inside the window or within one row of it
    And the page retains no more than 400000 DOM nodes after garbage collection at every sample
    And the figures of the overview are drawn
