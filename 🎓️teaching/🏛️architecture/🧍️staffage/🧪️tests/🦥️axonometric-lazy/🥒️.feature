@capability-staffage-axonometric
@oracle-ajv-staffage-axonometric-lazy
@comparison-ordered-json-v1
Feature: The axonometric depiction is loaded on demand
  The volume solids, the kernel tessellation and the hidden-line removal of the axonometric viewpoint are a chunk of their own, so a program that draws the planar viewpoints only never loads them. `loadAxonometric` and the asynchronous `depictAsync` and `modelSceneAsync` load it once.

  THE REFERENCE is ajv, an independent JSON Schema validator: it judges the scene metadata, the bilingual refusal and the byte identity of the pictures against schemas the oracle states, so the subject does not grade itself.

  @id-planar-needs-nothing
  @level-quick
  @mode-differential
  Scenario: Planar viewpoints need nothing
    Given a posed figure and nothing loaded
    When the side elevation and the plan are drawn
    Then they are drawn without the axonometric module

  @id-refused-by-name
  @level-quick
  @mode-differential
  Scenario: A synchronous axonometric depiction before the load is refused by name
    Given a posed figure and nothing loaded
    When the axonometric viewpoint is drawn synchronously
    Then it throws an error that names loadAxonometric in English and German and the two texts differ

  @id-async-loads
  @level-quick
  @mode-differential
  Scenario: The asynchronous depiction loads the module
    Given a posed figure
    When the axonometric viewpoint is drawn through depictAsync
    Then the picture is the one the synchronous depiction draws afterwards

  @id-load-once
  @level-quick
  @mode-differential
  Scenario: Loading twice loads once
    Given a loaded module
    When it is loaded twice at once and a CAD scene is asked asynchronously
    Then the CAD scene equals the synchronous one
