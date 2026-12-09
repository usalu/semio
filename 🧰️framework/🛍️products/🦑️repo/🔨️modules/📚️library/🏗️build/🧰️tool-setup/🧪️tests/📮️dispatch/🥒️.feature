@capability-tools-dispatch
@oracle-tools-dispatch-tree-sitter
@comparison-ordered-json-v1
Feature: Every declared subcommand of repo tools reaches its implementation
  The operations catalogue declares the subcommands of tools and the build entry dispatches each of them to the function that implements it. A subcommand without a dispatch site would fall into the generic usage refusal. The subject reads the dispatch sites of the build sources by their text, the independent reference reads the same sources as a syntax tree parsed by tree-sitter and finds the sites as conditions that name the subcommand.

  @id-catalogue-and-build-entry-agree-on-the-subcommands
  @level-fundamental
  @mode-differential
  Scenario: The catalogue and the build entry agree on the subcommands of tools
    Given the operations catalogue declares the subcommands of tools
    When the build entry dispatches repo tools
    Then the declared subcommands are exactly the setup, verify, list and exec subcommands that have a dispatch site

  @id-each-subcommand-has-a-dispatch-site
  @level-fundamental
  @mode-differential
  Scenario: Setup, verify, list and exec each have a dispatch site that runs their implementation
    Given the operations catalogue declares the subcommands of tools
    When the build entry dispatches repo tools
    Then setup, verify, list and exec each have a dispatch site that runs their implementation
    And a subcommand without a dispatch site would fall into the generic usage refusal
