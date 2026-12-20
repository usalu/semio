# Receiving operation drift repair

Descriptor run 20261220T092303020Z-73711-lg1bdx failed with E0599: receiving state matched removed ReceiveScoped. The work enum is byte-identical in live, 70a56c87cfe7 and 49057d1cb8cd: it declares ReceiveValue, ReceiveWithWorkValue and ReceiveObserved, not ReceiveScoped. The live state file equals 49057d1cb8cd and contains the stale arm; 70a56c87cfe7 had the same enum with different receiving-state architecture.

The current state implementation retains an explicit original Source scope and stores the native result before invoking its observer and settling that scope. Its unscoped entry now rejects the three typed variants. The scoped entry maps ReceiveValue to Receive, ReceiveWithWorkValue to ReceiveWithWork, and ReceiveObserved to Receive plus its observer; the existing outcome custody, observer refusal and scope accounting remain. RecoverValue retains the pre-existing recovery path. A job Rust scan found no remaining OriginalReceivingOperation::ReceiveScoped use.

Only 🧰️framework/🔨️modules/🧵️job/🛬️receiving/🎟️state/🦀️.rs changed. No snapshot or dependency changed, and no competing build was started. Compiler and runtime verification remain pending the resumed build.
