@capability-physical-kernel-lock
@oracle-python-fcntl-flock
@comparison-ordered-json-v1
Feature: Kernel File Lock Custody
  A physical compiler lock holds the operating system's advisory lock on the exact descriptor it opened until its
  owner closes it. An independent Python process takes `fcntl.flock` on a second descriptor of the same file and
  restates what the kernel answers while the lock is owned and after the owner closed it.

  @id-kernel-lock-retains-and-releases-the-original-descriptor
  @level-long
  @mode-conformance
  Scenario: A qualified POSIX process retains a physical compiler lock
    Then independent Python flock cannot acquire it while owned
    And Python can acquire it after actual owner close
    And progress and cancellation retain the actual Original invocation
