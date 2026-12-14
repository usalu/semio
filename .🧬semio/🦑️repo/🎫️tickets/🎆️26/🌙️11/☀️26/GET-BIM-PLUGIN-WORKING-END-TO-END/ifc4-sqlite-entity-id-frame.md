# IFC4 SQLite Entity ID Frame

Private frame delta 64a0e6522e46af781368355b6b243ead7f1ed641a84cd94b3eb6dbdab730d847 follows SQLite entity cursor 0b619501bfd3e5d39fd612430d8da71d0b72ca62efbd4887bd0035995c54debc. Replay correction cf955489752ef8228f94986b463071630666674a8529010f2dd0705be18b37c8 follows the frame.

The frame reads the original claimed SQL row ID text incrementally, checks canonical unsigned decimal and overflow, and transfers the value once with a retry-safe acknowledgement. The independent SQLite and Python oracle verify-ifc4-sqlite-entity-id.py passed for unsigned 64-bit maximum, leading zeros and overflow. The retained Rust fixture covers denial, retry and stable replay, but was syntax-checked only. Class name, nested values, retained catalog preparation and registration are not implemented by this increment.
