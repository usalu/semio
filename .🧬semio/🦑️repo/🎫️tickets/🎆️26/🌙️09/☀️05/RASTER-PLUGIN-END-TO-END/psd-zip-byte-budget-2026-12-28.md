# PSD prediction byte budgeting — 2026-12-28

The ZIP prediction correction no longer has a scanline floor. Its cursor admits at most the remaining sample-byte budget. For 16-bit big-endian samples it corrects the low byte first, retains carry, and corrects the high byte on a later admitted unit; the first sample and each row boundary reset the recurrence. The existing public decoder API is unchanged. The step loop now accounts decoded bytes and prediction bytes separately and does not start correction without remaining budget.

The neutral fixture records independent Python-predicted 8-bit and 16-bit rows with wraparound and both one-byte and mixed chunk schedules. The Rust law checks zero-budget stability, exact work/cursor counts, every intermediate buffer (including split samples), and final parity. A small isolated rustc witness used the exact product helper and test: missing-helper red 20261228T104115060Z-76111-0vcu93; green 20261228T104209416Z-78127-hdl2lo. The Python writer regenerated all 18 fixtures byte for byte (20261228T104236415Z-79204-aqrnvv); rustfmt parsed all changed Rust files (20261228T104245156Z-79530-cwdwdz).

The full codec and decoder state tests still await the existing one-job native harness; the witness does not validate the enclosing decoder, real framework integration or cancellation. Composite-plane copying on completion, metadata planning, RLE rows, input ownership and bounded retirement remain separate work. The original scanline report documents the previous intermediate state and is superseded by this byte-budget change.

The witness was rerun after adding an invalid odd-width 16-bit row case; it verifies refusal without cursor, carry or data mutation (20261228T104338097Z-81390-wz0t4w).
