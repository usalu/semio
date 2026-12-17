@capability-staffage-findings-worker
@oracle-ajv-staffage-findings-worker
@comparison-ordered-json-v1
Feature: Findings workers start under a Node heap limit
  The reference is Ajv, which independently validates the same catalog document.

  @id-node-heap-limit
  @level-quick
  @mode-differential
  Scenario: A valid document is checked when the parent has a heap limit
    Given a valid authored asset and a Node process with a heap size flag
    When the findings service checks the asset on a worker
    Then the worker starts and agrees with Ajv that the document is valid
