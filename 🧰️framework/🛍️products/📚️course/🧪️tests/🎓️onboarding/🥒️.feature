@capability-quiz-react-onboarding
@no-oracle-course-react-ui-structure
@comparison-ordered-json-v1
Feature: The overview opens first beneath a guided introduction that is dismissed, remembered and replayed
  A device with no learner and no completed introduction opens the overview, never an introduction page: the
  introduction is the shared anchored chrome laid above the overview in both languages, one step per general page
  of the overview and a first step that shows the language switch. Dismissing it, with Escape, leaves the overview
  open on the page the learner had, and the device remembers that it was read. Asking who the learner is happens
  in a dismissible, modal dialog above the overview; cancelling it with Escape returns focus to the button that
  opened it and the overview stays mounted throughout. The introduction can be replayed from the navigation.

  No third party can state this: when a dialog opens and what a device remembers is this renderer's own policy, so
  the case is held to the committed expectations of the design text (the `no-oracle` decision
  course-react-ui-structure) and the subject adapter fails on any scenario whose observed facts differ from them.
  The components of `@semio-tech/course-react` run in a jsdom window of their own and are driven through the
  events a learner causes. The vectors are shared://🎓️onboarding/🔣️.json with the four visits a device can make, the
  pages of the overview and the anchors of the introduction.

  @id-first-visit
  @level-fundamental
  @mode-conformance
  Scenario: A first visit opens the overview
    Given the visits shared://🎓️onboarding/🔣️.json of a device with and without a learner and with and without a completed introduction
    When the course arrives
    Then every visit opens the overview
    And there is no How it works page among the pages of the overview
    And dismissing the introduction leaves a visited page open and marks the introduction read

  @id-introduction-chrome
  @level-fundamental
  @mode-conformance
  Scenario: The introduction is the shared anchored chrome in both languages
    Given the course and the anchors shared://🎓️onboarding/🔣️.json
    When the introduction is built and rendered in English and in German
    Then it has one step per anchor, each introducing its anchor and the first showing the language switch
    And the veil shows the title of the course introduction in the language and Escape dismisses it once

  @id-guest-overview
  @level-fundamental
  @mode-conformance
  Scenario: A guest browsing the overview can ask to log in
    Given a guest with a completed introduction
    When the overview is rendered and the guest chooses to log in
    Then the overview shows its grid and no introduction card
    And the identity question is opened

  @id-identity-dialog
  @level-fundamental
  @mode-conformance
  Scenario: Logging in asks above the overview
    Given the identity question
    When it is rendered and cancelled with Escape
    Then it is a modal dialog and the course returns to the overview

  @id-introduction-is-remembered
  @level-long
  @mode-conformance
  Scenario: The introduction is remembered
    Given a device with no learner and no completed introduction and a proctor that is unavailable
    When the course arrives, the introduction is dismissed, the guest logs in and cancels and the introduction is replayed from the navigation
    Then the overview stays mounted through all of it and the device remembers that the introduction was read
    And cancelling restores focus to the button that opened the question and the replay shows the veil again
