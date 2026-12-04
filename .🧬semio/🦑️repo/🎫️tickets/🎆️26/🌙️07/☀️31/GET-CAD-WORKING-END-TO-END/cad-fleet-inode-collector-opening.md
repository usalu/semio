# Fleet inode collector opening report

The tools stage on Linux g1-m04 entered its ordinary inode recovery at about 22:39 CET, with 80,236 free inodes and a required 150,000. The collector opened by reporting 105.71 GiB as both the free amount and the allegedly unmet byte target. This mixed the regular byte-floor preamble with a targeted inode pass. It gave operators the wrong reason to investigate. Per-collector reporting already used inode counts.

Targeted inode recovery now renders the measured count and required inode target in the opening line using the existing bilingual recovery catalog. An unavailable measurement uses the existing unknown marker. Regular byte recovery retains its opening and admission behavior. Neither the scope and priority of collectors nor the stage floor changed.

The neutral inode fixture and independent SQLite formatting oracle reproduced the old byte-preamble error. After the change the complete disk-recovery file passed 28 tests and 275 assertions, including the English and German opening, inode count transitions, and stop at the required floor. The live Linux owner has not been modified or verified on this source version. At 22:40 it was still collecting with 80,265 free inodes; no admission result was observed.

A separate trace found a functional gap in the current inode sweep. Zero byte demand does run ordinary GC, but its CLI adapter omits the byte-pressure flag, and the cache planner skips pressure selection. An otherwise pressure-eligible quiet unit can therefore remain below its byte quota and age floor while the partition is out of inodes. This does not establish eligible units on the live worker. A first-party inode demand path is being investigated independently of the reporting fix.
