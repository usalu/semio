# Wgpu settlement corpus fixture repair

The shared fixture's operations 100–103 carry binary bodyBytes and no body string. settlements.test.ts previously encoded row.body for every case; encoding undefined produced empty bytes, which observeWgpuSettlements correctly classifies as a cancelled lane-10 terminal. The test now passes the authored binary bytes through Uint8Array.from and otherwise encodes the string. The invalid binary row remains unconfirmed and owner filtering is unchanged.

The same source/mock Vitest diagnostic reproduced the original 5/6 failure (20261228T140731026Z-16481-ll4u5x) and passed 6/6 after the test-only repair (20261228T140752587Z-17239-g8uz6q). This is diagnostic evidence, not a registered owner run or native compiler result. No production behavior changed.
