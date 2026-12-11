# Managed Rust Reclaim Snapshot

The active `repo-cache-reset:cache-reclaim-rust` grant belonged to repo door PID 99545 (parent 99515) and reported `loading`; the snapshot did not show a reclaim child or a freed-byte receipt. Two distinct managed collector process trees were also active: the host emergency `cache gc --reclaim=31675383808` and another `cache gc --reclaim=417329152`. Their process trees are independent, but their purpose and ownership should not be inferred beyond the reported commands.

The host collector started with about 2.43 GB free and the observed host had about 1.79 GB free, below the 14.50 GB hard floor. Rust and dependencies were hard; the most recent dependency attempt reported escalation and zero freed. No sufficient reclaim or signed-build admission was established. Wait for the owned terminal results and recheck governed capacity; no new collector or build was launched.
