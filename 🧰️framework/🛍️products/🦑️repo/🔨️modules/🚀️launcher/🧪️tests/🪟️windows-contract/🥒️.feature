@capability-repo-launcher-windows-contract
@no-oracle-launcher-windows-host
@comparison-ordered-json-v1
Feature: The launcher behaves on native Windows as it does on POSIX
  The Windows host of the launcher ties the runtime to the launcher with a job object, names the
  worktree by the kernel's final path, serves the resident pipe only to the own account and
  repeats the renames a scanner refuses for a moment. The structure sizes, offsets, error codes and
  waits of the Win32 documentation are frozen in shared://🪟️windows-contract/🔣️.json and every
  scenario states, as data, whether the host it ran on could exercise the Windows behaviour.

  @id-runtime-ends-with-launcher
  @level-quick
  @mode-conformance
  Scenario: The runtime ends with the launcher
    Given a launcher that runs the runtime as a child
    When the launcher is terminated from outside
    Then the runtime ends too, as it would after exec on POSIX

  @id-job-limit-layout
  @level-fundamental
  @mode-conformance
  Scenario: The job limit block has the layout of the Win32 structure
    Given the documented layout of JOBOBJECT_EXTENDED_LIMIT_INFORMATION in shared://🪟️windows-contract/🔣️.json
    When the launcher reports the layout it passes to the job
    Then the size and the offsets of the limit flags, the counters and the memory limit are the documented ones

  @id-worktree-has-one-name
  @level-quick
  @mode-conformance
  Scenario: The worktree has one name
    Given the same checkout spelled with another drive-letter and component case or through a link
    When the launcher and the runtime name the worktree
    Then both answer the kernel's final path, so they reach the same service

  @id-only-the-own-account-serves-the-pipe
  @level-quick
  @mode-conformance
  Scenario: Only the own account serves the pipe
    Given a pipe of the service
    When the launcher dials it
    Then it keeps the pipe only when the serving process runs as the caller
    And it waits about 250 ms while every instance is busy and then refuses

  @id-scanner-hold-is-transient
  @level-fundamental
  @mode-conformance
  Scenario: A scanner's brief hold is transient
    Given access denied or a sharing violation on a rename
    When the host classifies the refusal
    Then provisioning repeats the rename for those two and treats every other error as final
