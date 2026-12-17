# Serve journal launcher repair

The installer run `20261216T180355230Z-86907-yd9hl8` failed because the native serve status, wait and logs callers used the authored read-only `Record` methods while the journal owner exposed only fields. The journal owner now exposes eight typed accessors for name, phase, URL, log bytes, exit code, failure, first failure and log file. They borrow strings or copy scalar values directly; event folding, serialization, lifecycle and the command/log call sites are unchanged.

The existing managed Bun/SQLite API law passed in `20261216T181335211Z-2208-6mcc19` (1 test / 16 assertions). The first invocation `20261216T181324184Z-1865-msxehc` was refused because its path omitted the required `./`; the corrected run passed. The native language-neutral journal scenario law now also compares every accessor to its serialized record; it awaits the coordinated launcher compilation. No separate native build or installer was started.
