@capability-quiz-react-assignment-clip-pages
@no-oracle-course-react-ui-structure
@comparison-ordered-json-v1
Feature: Assignments and learning clips are two more general pages of the home overview
  A course that has assignments and learning clips shows two more general cards beside the quizzes, in the shared
  order, and one without them shows its five cards as before; no list of assignments stands above the overview.
  The assignments page has a card per exercise with its emoji, title, description and a direct download; opening
  one shows the PDF of the learner's language inside the page, once the page is opened and not before, with a
  download, a tab of its own and the way back, and Escape closes it back to the assignments. The clips page shows a
  poster per clip, links a clip hosted for the learner's language to that site in a tab of its own and says that
  a clip without an address is coming soon; the page of a clip shows its poster, its state and the way back.

  No third party can state this: which pages a course has and what they show is this renderer's own policy, so the
  case is held to the committed expectations of the design text (the `no-oracle` decision course-react-ui-structure)
  and the subject adapter fails on any scenario whose observed facts differ from them. The components of
  `@semio-tech/course-react` run in a jsdom window of their own and are driven through the events a learner causes.
  The vectors are shared://🎞️assignment-clip-pages/🔣️.json with the pages, their entries, parents and labels, the
  built posters, the addresses of the viewer and of the hosted clips.

  @id-general-pages
  @level-fundamental
  @mode-conformance
  Scenario: A course with assignments and clips has two more general cards
    Given the course and the vectors shared://🎞️assignment-clip-pages/🔣️.json
    When the overview lists its general pages
    Then assignments and clips follow the quizzes, and a course without them shows its five cards as before
    And no list of assignments stands above the overview

  @id-page-hierarchy
  @level-fundamental
  @mode-conformance
  Scenario: The entries, parents, addresses and labels of both pages are derived from the course
    Given the course and the vectors shared://🎞️assignment-clip-pages/🔣️.json
    When the entries, parents, addresses and labels of the pages are asked in both languages
    Then they are the committed ones and every page has one address

  @id-assignment-pdf
  @level-fundamental
  @mode-conformance
  Scenario: An assignment shows its PDF in the learner's language
    Given the assignments page is open
    When the learner opens an assignment
    Then its PDF of the learner's language is shown inside the page
    And the page offers a download of that PDF, a tab of its own and the way back
    And no PDF loads before the page is opened

  @id-assignment-cards
  @level-fundamental
  @mode-conformance
  Scenario: Every assignment is a card with a direct download
    Given the assignments page is open in each language
    When its cards are read
    Then every card has its title linking to its page, its description and the download of the PDF of the language

  @id-clip-cards
  @level-fundamental
  @mode-conformance
  Scenario: A clip shows its poster and its hosting state
    Given the clips page is open
    Then every clip shows its poster
    And a clip with an address for the learner's language links to that site in a tab of its own
    And a clip without one says it is coming soon
    And a clip whose poster was not built shows a designed placeholder

  @id-clip-page
  @level-fundamental
  @mode-conformance
  Scenario: A clip's page shows its poster, its state and the way back
    Given a hosted clip's page is open
    When the learner chooses the way back
    Then the clips page is opened
