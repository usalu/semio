@capability-quiz-clips
@oracle-course-ajv-structure
@comparison-ordered-json-v1
Feature: A course offers learning clips whose hosting is added later
  A clip is a course-owned document of a topic (`🧬️schema/🔣️.json`, `$defs/Clip`): an id, the topic it belongs to, an
  emoji, a title and a description in every course language, a poster that is a PNG file name without a path, and
  optionally the addresses of the hosted clip per course language — HTTPS with a host and no whitespace, never empty.
  The owned validator `courseIssues` accepts a course with it, the projection `courseView` hands it to learners
  unchanged — a clip without an address stays without one — and `courseViewIssues` accepts that view.

  THE REFERENCE is ajv (draft-07, `strict: false`) reading the normative schema itself: a course is accepted by the
  schema exactly when every clip of it is, and the document ajv hands back after dropping everything the schema does
  not name is what the view must carry. What no schema can say — the topic exists, no page of the course has two
  addresses — is restated beside it in the adapter from this text. The subject is `@semio-tech/course`.

  The committed samples are shared://🎬️clips/🔣️.json with three valid clips, one of them without an address, and twelve
  documents that each break one named rule.

  @id-hosting-added-later
  @level-fundamental
  @mode-differential
  Scenario: A topic offers learning clips whose hosting is added later
    Given the committed samples shared://🎬️clips/🔣️.json
    When the course holding each valid clip is validated and projected for learners
    Then the course is accepted and the view carries exactly the clip the schema defines
    And the view itself is accepted

  @id-bounded-and-safe
  @level-fundamental
  @mode-differential
  Scenario: Clip metadata remains bounded and safe
    Given the committed samples shared://🎬️clips/🔣️.json
    When the course holding each broken clip is validated
    Then every one of them is rejected, as the schema rejects it

  @id-unknown-topic-and-duplicates
  @level-fundamental
  @mode-differential
  Scenario: A clip names a topic of the course and an address no other page has
    Given the committed samples shared://🎬️clips/🔣️.json
    When a course whose clip names an unknown topic or whose clips repeat is validated
    Then it is rejected although the schema accepts it

  @id-one-address-per-page
  @level-fundamental
  @mode-differential
  Scenario: Every page has one address
    Given the committed samples shared://🎬️clips/🔣️.json
    When a clip or an assignment is named like a quiz, a topic, a root page or another clip and the course is validated
    Then the course is rejected, and a clip of its own name beside an assignment is accepted
