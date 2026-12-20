# Native retirement backend type audit 2026-12-20

The live `NativeRetirementBackendV1` interface in `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️retirement-backend/🟦️.ts` omits `childSuperseded`. The fixed and persistent bindings both provide `(custody: unknown) => boolean`, and `settleSuccessfulNativeStorageChildV1` calls it after authorizing a successful child retirement. The supported backends already implement this at runtime. Add `childSuperseded(custody: unknown): boolean;` to the interface to reconcile the contract with both implementations and the caller; this addresses the TS2339 caller error and two TS2353 binding errors in `dec20-launcher-tsc.log`.

The call is reached during funded child retirement/cleanup, through `retireNativePlatformFundedChildStorageV1`; it is not called by initial backend registration or module startup. The errors can nevertheless block a strict TypeScript gate. No source was changed in this audit.
