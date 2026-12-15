@capability-staffage-check-pool
@oracle-numpy-staffage-check-pool
@comparison-ordered-json-v1
Feature: Memory-budgeted worker pool of the catalog check
  The catalog check spreads the independent tasks of an asset over worker threads. The pool holds as many workers as fit a resident-memory budget, never fewer than one, and the report does not depend on the pool size.

  THE REFERENCE is numpy and the Python standard library: numpy states the fitting rule over a grid of budgets and measured worker sizes (`floor((budget - base) / (perWorker × 1.25))`, clipped to 1..size, one worker until a worker has been measured, no limit without a budget; `🧫️fixtures/🧵️check-pool-memory/🔣️.json` is written by `🐍️.py`), and `concurrent.futures` shows that a pool returns results in task order for any size and that cancelling stops the queued tasks. The subject answers the same statements with the owned pool.

  @id-fitting-rule
  @level-quick
  @mode-differential
  Scenario: The number of workers that fit a budget equals the numpy rule
    Given a grid of budgets, process bases, measured worker sizes and pool sizes
    When the owned pool asks how many workers fit
    Then every answer equals the numpy rule, including one worker before any measurement and the whole pool without a budget

  @id-coils-serialised
  @level-quick
  @mode-differential
  Scenario: A worker too large for the budget runs serially
    Given an asset whose single busy worker holds 1.2 GB and a budget of 1.5 GB
    When the owned pool asks how many workers fit
    Then exactly one worker fits, as numpy states

  @id-budget-bounded
  @level-quick
  @mode-differential
  Scenario: A pool under a budget no second worker fits never runs two workers
    Given a catalog asset and a pool of four workers with a budget of one megabyte
    When the asset is checked through the pool
    Then at most one worker ran at a time and the report equals the sequential report

  @id-same-verdicts
  @level-quick
  @mode-differential
  Scenario: The report does not depend on the pool size
    Given a catalog asset and pools of one, two and three workers without a budget
    When the asset is checked through each pool
    Then every report equals the sequential report, task for task in the same order, and the larger pools ran more than one worker

  @id-cancellation
  @level-quick
  @mode-differential
  Scenario: Cancelling stops the pool
    Given a pooled check that is cancelled while its tasks run
    When the abort signal fires
    Then the check rejects with the abort reason and no task finishes after it
