# Evaluation Reason Wire Token

DIN capture rkSwBd reported that EvalReason lacked the as_str method used by editor-wiring. Its existing owner now exposes an exhaustive inverse for the four existing parser tokens: edit, commit, remedy and manual. The neutral evaluation-args fixture is exercised by existing native parser and payload laws; the command-args law now also asserts the returned canonical token.

The independent SQLite/source law evaluation-reason-law.py was red in 20261220T220957271Z-21535-38238o and green in 20261220T221009587Z-22053-vl8cz5. Pinned nightly rustfmt parsed owner and test in 20261220T221021627Z-22523-4qy7an. Native compilation remains pending.
