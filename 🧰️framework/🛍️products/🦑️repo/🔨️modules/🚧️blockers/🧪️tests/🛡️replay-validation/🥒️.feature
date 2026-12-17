@capability-repo.blockers.replay
@oracle-jsonschema-repo-blockers
@comparison-ordered-json-v1
Feature: Replay applies only lines that conform and reports every other line as a warning
  A worker without the `repo` binary appends a `semio.event/1` line by hand, so the replay judges
  every payload against `🧬️schema/🔣️.json` before the projection applies it. A line with a member the
  schema does not declare, a malformed blocker id, a missing member, an unknown kind, an origin that
  is not its stream, a report whose id is not `<origin>-<sequence>`, an accepted triage without a
  priority, a duplicate triage without `duplicateOf`, a `duplicateOf` on another decision, a
  duplicate of itself, of an unknown blocker or one that closes a cycle is not applied and surfaces as a
  warning with its origin and sequence, instead of silently disappearing. The oracle decides the
  payload shape with `jsonschema`.

  @id-invalid-lines-become-warnings
  @level-fundamental
  @mode-error
  Scenario: Every invalid hand-appended line is skipped and warned about
    Given the replay script of shared://📥️scenarios.json with hand-appended lines
    When every step runs through the implementation and the stream is replayed
    Then the rows equal the oracle and the warnings name exactly the lines the oracle refuses
