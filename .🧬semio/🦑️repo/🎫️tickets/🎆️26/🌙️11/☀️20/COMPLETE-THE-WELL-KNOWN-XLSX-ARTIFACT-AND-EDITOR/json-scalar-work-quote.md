# JSON Scalar Work Quotes

`🗑️generated/json-scalar-quote-fix/{primitive.rs,value.rs,hashes.json}` stages two quote-only changes against the recorded fe overlay preimages. For a one-byte numeric source, the raw ClipboardOctetReader charges four Work. The octet bridge adds one and the primitive reducer adds two for numbers or one for literals, so the actual per-turn preflight is seven or six, not eight or seven. The primitive quote now uses that same arithmetic.

For the ASCII string window of one byte, the raw reader charges four, the window bridge adds one, and the ASCII loop reserves one comparison plus one cursor update: seven Work rather than eight. At end-of-input, the window preflight still reserves the one-byte comparison budget even though no byte is returned; the corrected quote preserves that preflight. Copy extents are unchanged. These changes do not modify any generic parser or source execution.

`law.py` extracted the actual specialized quote methods and compiled them against minimal modeled octet/type definitions; number, literal, ASCII and EOF Work arithmetic passed, with an independent SQLite arithmetic check. It does not prove actual production type sizes, source receipts or the identity of the observed 176-byte driver turn. The root's real driver trace and native Work-8 retry remain required. No overlay or live file was modified.
