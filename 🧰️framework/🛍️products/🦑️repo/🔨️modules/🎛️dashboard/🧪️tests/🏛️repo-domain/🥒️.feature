@capability-repo.dashboard.repo-domain
@no-oracle-repo-dashboard-repo-domain
@comparison-ordered-json-v1
Feature: Repo commands are actions of the repo domain
  Managed dashboard tasks answer statutes, goals, trees and tickets through the Rust domain crates.
  The registry offers each action as a command with a key of its own. See `repo-dashboard-repo-domain`.

  @id-repo-actions-run-in-process-against-the-domain-crates
  @level-fundamental
  @mode-conformance
  Scenario: Repo actions run in process against the domain crates
    Given an empty workspace
    When the statute catalog, the trees, the goal list and an absent ticket are asked for
    Then the Rust domain crates answer in process

  @id-every-action-has-a-distinct-key-the-registry-grammar-accepts
  @level-fundamental
  @mode-property
  Scenario: Every action has a distinct key the registry grammar accepts
    Given all repo actions
    When their keys are derived
    Then all keys differ
    And each one is a valid repo command identity
