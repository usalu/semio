# Reconcile running task history after the daemon reconnects

An operator can lose the daemon connection while a task is running. Another view can stop and forget that task before the first view reconnects. Attach streams the daemon's complete retained session inventory. The resume list controls which sessions supply terminal replay. The terminal previously merged the returned rows and retained any missing old Running, Pending or Stopping row. Starting the same task then focused its stale output tab because launch coalescing treats those statuses as active.

The terminal now remembers its previously observed live sessions when its connection attaches. Each snapshot page and live session update accounts for the identities it observes. On the final page, missing observed live sessions become Interrupted. Their output widgets and accumulated log contents stay available. Unsent starts and unconfirmed launch receipts remain in their existing delivery state. An interrupted or unsolicited inventory cannot settle an absent task.

The neutral fixture covers complete, partial and aborted snapshots, identities present on earlier or later pages, locally queued and unconfirmed starts, existing settled history, and ordinary pages outside attach. SQLite reproduced all eleven expected outcomes and identified three orphaned live states in the original reducer in run 20261216T075806382Z-62868-b2nukd.

The English and German terminal event fixture also verifies log content and relaunching with a new session identity. The repository source limits inventory passed for the live terminal, core and full terminal law package in run 20261216T080013550Z-66905-8g4fnn. The exact-source terminal suite linked against q0571dd release dependencies and passed 5/5 in run `20261216T075956067Z-66485-zl5ojn`. The workspace fixture runner exercised live event handlers and terminal widgets in memory.

The production reducer, event fixture and neutral cases in corrected frozen source `eb2b9c99a67a2300397c73bb9e39e4c2883744dc4ff24dd4838e3d8bbbfab3c9` match the exact tested bytes and receipt. Run `20261216T080623691Z-77010-y0kd1m` verified all three SHA-256 values.
