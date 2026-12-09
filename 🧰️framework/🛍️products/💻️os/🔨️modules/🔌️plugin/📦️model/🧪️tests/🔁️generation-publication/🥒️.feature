@capability-os-plugin-model-generation-publication
@no-oracle-os-plugin-model-generation-publication
@comparison-ordered-json-v1
Feature: A long-lived reader of one component generation never blocks the publication of the next
  A component model generation is a directory named by the digest of its receipt, sources and contract. A
  reader holds a shared lease on the directory it resolved from the head; a publication stages the next
  generation, promotes the head and reclaims every superseded generation nobody holds any more. The case runs
  real holder processes against the real lease directory and the real head, so the incident this contract
  exists for (a reader of N delaying the publication of N+1) is exercised as it happened. The generation names
  themselves are judged against an independent SHA-256 in the case generation-digest.

  @id-reader-does-not-block-publication
  @level-quick
  @mode-conformance
  Scenario: A reader holds generation N while generation N+1 is published
    Given the committed publication vectors shared://🔁️generation-publication/🔣️.json
    And a plugin whose head names generation N and a live process holding the shared lease of N
    When generation N+1 is staged and promoted
    Then the publication completes without waiting for the reader
    And the bytes of N are untouched and N stays in the head's reclamation ledger
    And a reader that resolves the head afterwards is handed generation N+1

  @id-holder-leaves-and-ledger-empties
  @level-quick
  @mode-conformance
  Scenario: The holder leaves and the next publication reclaims what it held
    Given the committed publication vectors shared://🔁️generation-publication/🔣️.json
    And generation N is superseded and its holder has exited
    When generation N+2 is promoted
    Then no superseded generation remains and the ledger is empty

  @id-identical-republication-reuses-in-place
  @level-quick
  @mode-error
  Scenario: The same generation is published again while a reader holds it
    Given the committed publication vectors shared://🔁️generation-publication/🔣️.json
    And a live process holding the shared lease of the current generation
    When the identical bytes are staged as an immutable publication
    Then the existing directory is reused in place without waiting
    And replacing it through the exclusive path is blocked by the reader, which is the incident
