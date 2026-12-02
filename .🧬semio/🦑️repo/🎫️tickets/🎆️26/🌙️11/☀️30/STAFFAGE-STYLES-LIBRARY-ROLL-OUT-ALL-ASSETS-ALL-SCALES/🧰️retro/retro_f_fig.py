"""📻 Retro-f figure board: the retro-a board (`retro_a_fig.Fig` on the retro-c kit) reading the study sheets of retro-f.

Study sheet of an asset: `<bun> retro-c-study.ts <category/slug> ../🗑️generated/retro/retro-f/study-<slug>.json`.
@see ../🎚️retro-scale-rules.md
"""
import retro_a_fig as board
from retro_a_fig import Fig, arc, bez, blob, decisions, spindle, taper, turn  # noqa: F401

board.kit.STUDY = board.kit.TICKET / "🗑️generated" / "retro" / "retro-f"
