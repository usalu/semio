# Board2d constructor readiness

Added selection_action: None to four complete Board2dScene literals: Puzzle 2D editor canvas and viewer board, and Puzzle 5D editor and viewer 2D windows. Both viewers are read-only; the editors have no structured selection action like Trinity’s applyBoardSelection, so None preserves their existing board-event route and does not advertise an unsupported extended selection capability.

Repository search found no other complete production Board2dScene literals outside these four; other callers use base/struct update and Trinity sets its own action. A lightweight field-name comparison against the live struct found all named fields in the four files; this is a source check, not a Rust type check. No build was started.
