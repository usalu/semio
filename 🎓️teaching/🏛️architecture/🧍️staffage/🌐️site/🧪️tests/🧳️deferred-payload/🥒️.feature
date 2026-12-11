@capability-staffage-deferred-payload
@oracle-rollup-staffage-deferred-payload
@comparison-ordered-json-v1
Feature: A release build keeps catalog payloads out of the bundler until the chunks are rendered
  The bundler holds several copies of every string literal it parses. A release build therefore serves each catalog asset and rendition as a short marker module, checks the asset as before, and swaps the real payload into the rendered chunk afterwards, one chunk after the other. The development server keeps serving the full module with the address of its findings.

  THE REFERENCE is Rollup, run by Vite: the same plugin without deferral inlines every payload into the module the standard way, and the chunks the deferred path renders must be byte-identical to the chunks Rollup renders from the inlined modules.

  @id-bundle
  @level-quick
  @mode-differential
  Scenario: A deferred build renders the chunks Rollup renders from the inlined payloads
    Given an entry that imports a valid catalog asset and a catalog rendition dynamically
    When it is bundled for a release with deferred payloads and, as the reference, with inlined payloads
    Then every chunk of the deferred build is byte-identical to the chunk of the reference build
    And no marker is left in any chunk

  @id-gate
  @level-quick
  @mode-differential
  Scenario: A deferred release rejects an invalid asset exactly as the inlined release does
    Given an entry that imports a catalog document with a zero physical dimension
    When it is bundled for a release with deferred payloads and, as the reference, with inlined payloads
    Then both builds fail with the same message naming the authored file and the finding

  @id-dev-server
  @level-quick
  @mode-differential
  Scenario: The development server serves the same full module with or without deferral
    Given a valid catalog document and a plugin that serves
    When its asset module is loaded with deferred payloads and, as the reference, without
    Then both modules are identical, carry the address of their findings and hold no marker
