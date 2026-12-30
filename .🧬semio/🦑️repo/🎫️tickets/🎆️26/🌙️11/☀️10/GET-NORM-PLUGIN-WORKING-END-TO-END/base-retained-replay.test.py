from pathlib import Path
import sqlite3
s=Path(__file__).with_name("run-held-base-norm-wasi-artifact.ts").read_text()
db=sqlite3.connect(":memory:")
for needle in ("--describe-retained","87f08aff427358269d9b2d61df2772ed2dd31a4720fdfdc7d39109f1943803b6","withVerifiedCheckoutSnapshotV1({workspace,digest:retainedDigest,signal:control.signal},consumeSnapshot)","withFrozenReleaseSourceLaneV1(workspace,snapshot,invocation,control","withCapturedCargoArtifactsTaskV1","guest-describe"):
 assert db.execute("select instr(?,?)",(s,needle)).fetchone()[0]>0,needle
print("retained Base routing: 6 checks passed")
