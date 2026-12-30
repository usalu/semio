# Native image runner test contract

The restored runner test imported ownedNativeImageRunnerV1 from the cleanup command, but the live cleanup command uses nativeImageOwnedProbeRunnerV1 from its dedicated probe owner. The test now calls that owner with its actual control and bounded output arguments and opens or receives the existing invocation context. No production source changed.

The focused suite passed (20261227T073826618Z-82144-0w78p2): eight census fixture outcomes plus held and unheld temporary backing checks, with an independent Python lsof oracle, 12 assertions.
