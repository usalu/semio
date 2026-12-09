@capability-quiz-assignments
@oracle-course-ajv-structure
@comparison-ordered-json-v1
Feature: A course offers printable assignments in each course language
  An assignment is a course-owned document of a topic (`🧬️schema/🔣️.json`, `$defs/Assignment`): an id, the topic it
  belongs to, an emoji, a title and a description in every course language, and per language one PDF — its namespace
  `course`, an id, a file name ending in `.pdf` without a path, and the explicit build producer that makes it. The
  owned validator `courseIssues` accepts a course with it, the projection `courseView` hands it to learners
  unchanged, and `courseViewIssues` accepts that view.

  THE REFERENCE is ajv (draft-07, `strict: false`) reading the normative schema itself: a course is accepted by the
  schema exactly when every assignment of it is, and the document ajv hands back after dropping everything the schema
  does not name is what the view must carry. What no schema can say — the topic exists, no page of the course has
  two addresses — is restated beside it in the adapter from this text. The subject is `@semio-tech/course`.

  The committed samples are shared://📝️assignments/🔣️.json with the valid assignment and eight documents that each break
  one named rule.

  @id-localized-assignments
  @level-fundamental
  @mode-differential
  Scenario: A topic offers a printable assignment in each course language
    Given the committed samples shared://📝️assignments/🔣️.json
    When the course holding each valid assignment is validated and projected for learners
    Then the course is accepted and the view carries exactly the assignment the schema defines
    And the view itself is accepted

  @id-bounded-and-safe
  @level-fundamental
  @mode-differential
  Scenario: Assignment metadata remains bounded and safe
    Given the committed samples shared://📝️assignments/🔣️.json
    When the course holding each broken assignment is validated
    Then every one of them is rejected, as the schema rejects it

  @id-unknown-topic-and-duplicates
  @level-fundamental
  @mode-differential
  Scenario: An assignment names a topic of the course and an address no other page has
    Given the committed samples shared://📝️assignments/🔣️.json
    When a course whose assignment names an unknown topic or whose assignments repeat is validated
    Then it is rejected although the schema accepts it
