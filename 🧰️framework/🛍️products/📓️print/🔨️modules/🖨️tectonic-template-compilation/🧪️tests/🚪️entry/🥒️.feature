@capability-print-compilation-entry
@oracle-ajv
@comparison-ordered-json-v1
Feature: The compilation entry keeps the caller workspace and the runtime bundle apart
  The actual compilation router is created from a genuine native invocation of a private repository. Its workspace is the caller's repository, its runtime bundle stays in the source checkout, every authored command is routed and copied invocation data cannot create a router.
  Malformed commands fail before any compiler or store effect. The reference is the JSON Schema of the authored command arguments, evaluated by ajv.

  @id-entry-workspace-authority
  @level-quick
  @mode-differential
  Scenario: Routing authored commands in an isolated caller workspace
    Given a genuine native invocation for a private repository and the committed command fixture
    When the actual compilation router is created
    Then its workspace equals the native caller workspace and its runtime bundle remains in the source checkout
    And copied invocation data cannot create a router

  @id-entry-refusals
  @level-quick
  @mode-error
  Scenario: Malformed commands are refused as the argument schema refuses them
    Given the committed refusal arguments
    When each is run through the actual compilation entry
    Then the entry refuses it with the committed error exactly where ajv rejects the arguments
