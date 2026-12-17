@capability-staffage-deferred-payload
@oracle-rollup-staffage-deferred-payload
@comparison-ordered-json-v1
Feature: A release build keeps catalog payloads out of the bundler until the chunks are written
  The bundler holds several copies of every string literal it parses, and a finished bundle holds every chunk text at once. A release build therefore serves each catalog asset and rendition as a short marker module, checks the asset as before, lets the bundler write the chunks with the markers in them, and only then swaps the real payload into each written file, one file after the other, through a temporary name next to it. A build that writes nothing swaps in the bundle instead. A build that stops before the last swap leaves a mark in the output folder, never a folder that looks finished. The development server keeps serving the full module with the address of its findings.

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

  @id-after-write
  @level-quick
  @mode-differential
  Scenario: A deferred build that writes swaps the payloads into the written files
    Given an entry that imports a valid catalog asset and a catalog rendition dynamically
    When it is bundled and written for a release with deferred payloads and, as the reference, with inlined payloads
    Then the chunks are written with markers and the bundle holds markers when the writing ends
    And every file of the deferred output folder is byte-identical to the file of the reference output folder
    And no marker, no temporary file and no unfinished mark is left

  @id-failure
  @level-quick
  @mode-differential
  Scenario: A swap that fails leaves an unfinished mark and no finished-looking folder
    Given an entry that imports a catalog rendition dynamically
    When the rendition file disappears after the chunks are written and, as the reference, before the build starts
    Then both builds fail with a message naming the rendition file
    And the deferred output folder holds the unfinished mark and a chunk that still has its marker
    And no temporary file is left

  @id-changed-input
  @level-quick
  @mode-differential
  Scenario: A concurrent catalog edit cannot replace an already checked module
    Given a valid asset and a rendition imported by a release
    When either file changes between loading and writing the payload
    Then no completed release contains the replacement bytes under the original module identity
