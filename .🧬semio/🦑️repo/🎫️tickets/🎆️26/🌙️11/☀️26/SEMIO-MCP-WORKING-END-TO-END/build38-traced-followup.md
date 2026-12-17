# Build38 traced follow-up

At 09:37 the traced BIM replay was still preparing: request 6 reported `loading-document` at 66.935 seconds; its trace recorded poll 6 `Running 97/98`, with no invocation or primary fault yet. The Note coordinate run had returned open and snapshot; open reported cursor 1 and head `edit-1ac692be7290c15b`. No later Note result was present in that snapshot. Text39 had reached stdio binary-editor compilation; its tail contained compiler warnings and did not establish a final result. These are point-in-time observations, not completion claims.

A later snapshot shows archive `Ready 2158/2158` at poll 217 and 263.9 seconds. A following input with 233 nodes was emitted; request 6 still had no prepare reply and last reported loading progress 0.9 at 300.783 seconds. The trace contained no `ReadHistory`, `PureCommand`, cleanup continuation, or typed fault lines at that observation, so it cannot locate the previous 181.44-second invoke failure in any of those owners.
