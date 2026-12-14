# ASCII Bridge and Control Close Audit — 2026-12-13

No actionable source flaw identified in the requested scope. The JSON bridge limits plain printable ASCII to `Atom::plain_ascii_limit`, the fixed cell length minus current length; raw insertion independently checks the end against ATOM_BYTES. Quote, backslash, controls and non-ASCII stop the ASCII prefix and use the existing character/escape path. The default writer limit is zero, preserving its old path.

ControlFrameReceiver::close_step returns `Result<RetainedCloneStep, ValueError>`; its reactor caller wraps this in the expected completed RetainedWorkPoll. The owning close_original_effect_step accepts `E: Into<OriginalTurnPrimary>`, and `From<ValueError> for OriginalTurnPrimary` exists. This is a source check, not a compile or runtime result. No edits or builds.
