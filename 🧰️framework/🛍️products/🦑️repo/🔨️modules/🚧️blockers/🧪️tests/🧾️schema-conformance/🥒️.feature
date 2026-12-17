@capability-repo.blockers.schema
@oracle-jsonschema-repo-blockers
@comparison-ordered-json-v1
Feature: Every event and projection row conforms to the schema
  `🧬️schema/🔣️.json` is the single source of the four payloads, the semio.event/1 record and the
  projection row. `jsonschema` (draft 2020-12) judges every event data payload, every record and
  every ranked row the scenarios produce, and the accepted and refused payload cases, so a worker
  that appends a line by hand follows the same contract as the implementation.

  @id-events-and-rows-conform
  @level-fundamental
  @mode-conformance
  Scenario: The events and rows the implementation writes are valid against the schema
    Given the three scripts of shared://📥️scenarios.json
    When the implementation replays every origin log and lists every row
    Then the events and rows equal the oracle, which validates each of them against the schema

  @id-payload-cases-are-judged-alike
  @level-fundamental
  @mode-conformance
  Scenario: The implementation accepts and refuses the payload cases as the schema does
    Given the schema cases of shared://📥️scenarios.json
    When the implementation parses every case as its payload type
    Then each accepted flag equals the validity the schema assigns
