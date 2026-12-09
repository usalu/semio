@capability-os-plugin-model-file-budget
@oracle-os-plugin-model-jsonpatch
@comparison-ordered-json-v1
Feature: The component model request admits every file its publisher writes
  A reader asks for one generation of the component model and grants the publisher a budget of files. The
  budget is the size of the complete published roster: the component, the descriptor and its pack, the receipt,
  the sources, the host-guest contract record and the actor preparation image and receipt, plus the emitter
  binding of a prototype. The subject is the owned `componentModelRequestV1` together with the policies that
  name those files; the reference resolves the RFC 6901 pointers of the four published schema documents with
  python-json-patch and counts the union of the files they name, from outside the TypeScript runtime.

  @id-budget-covers-complete-roster
  @level-fundamental
  @mode-differential
  Scenario: The file budget covers the complete published roster
    Given a prototype and a release component model publication with actor preparation and every optional sidecar shared://📏️file-budget/🔣️.json
    When the reader requests that generation
    Then the request's file budget equals the size of the complete roster
    And the roster derived from the schema documents names the same files
