Feature: Micro-commit metrics count the index once per blob
  The metric footer counts the content a micro-commit records: the index, not the worktree.
  Every blob is counted once and remembered by its object id in the git directory, so a checkpoint
  after a commit only counts the blobs it changed. A warm scan must equal a cold scan.
  The fixture shared://micro-commit-metrics-cache/cases.json holds counts derived by hand from the file bytes.

  Scenario: warm-cache-equals-cold-scan-of-the-index
    Given a committed repository whose HEAD was scanned once
    And edits and a new file are staged, a file is removed from the index and the worktree carries further unstaged edits
    When the index is scanned with the warm cache and again after the cache is deleted
    Then both scans equal the fixture counts per language and ignore the unstaged edits
