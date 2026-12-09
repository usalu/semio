@capability-script-process-drain
@no-oracle-script-process-own-law
@comparison-ordered-json-v1
Feature: A draining Original never lets accepted work outlive it
  Accepted work may admit further operations beneath a live owner while an Original or loan joins its work. The admission
  rules (what is admitted beneath a live accepting owner, what is refused at the top level, and that nothing is admitted once
  cancellation fired) are a policy of this repository, so no third-party library adjudicates them and the case is a recorded
  no-oracle case.

  @id-work-accepted-beneath-a-live-owner-is-joined
  @level-quick
  @mode-conformance
  Scenario: Work accepted beneath a live owner while the Original joins its work is joined
    Given the committed rows shared://🌊️drain/🔣️.json and an Original whose callback returned and whose accepted work is still settling
    When that work's continuation admits a new operation beneath a still live owner right away
    Then the new operation is joined before the Original settles

  @id-admission-after-the-join-is-refused
  @level-quick
  @mode-conformance
  Scenario: Admission after the join observed the owner empty is refused
    Given the committed rows shared://🌊️drain/🔣️.json of an Original or resource loan whose join has just observed no accepted work
    When any continuation, however many asynchronous steps later, admits an operation beneath a live owner
    Then the operation is either joined before settlement or refused
    And no admitted operation completes after the Original or loan has settled

  @id-draining-original-admits-only-beneath-a-live-owner
  @level-quick
  @mode-conformance
  Scenario: A draining Original admits only beneath a live owner
    Given an Original whose callback returned while accepted work is still settling
    When that work requests a new top-level control, a new top-level loan or a new nested process envelope
    Then every one of them is refused
    And an operation or narrowed control beneath the still live accepting owner is admitted

  @id-cancelling-a-draining-original-closes-admission
  @level-quick
  @mode-conformance
  Scenario: Cancelling a draining Original closes admission beneath its live owners
    Given an Original whose callback returned while accepted work is still settling
    When its cancellation signal fires and that work requests a new operation beneath a still live owner
    Then the request is refused with the cancellation reason
    And the accepted work is still joined before the Original settles
