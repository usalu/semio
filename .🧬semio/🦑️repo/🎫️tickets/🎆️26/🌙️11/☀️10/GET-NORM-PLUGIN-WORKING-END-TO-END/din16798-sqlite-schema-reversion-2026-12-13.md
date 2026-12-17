# DIN 16798 SQLite Schema Reversion

Broad run 20261213T101743659Z-99421-kbbcys failed in the TypeScript SQLite decoder because its six expected effectiveness, pressure, wind and steady-pressure tables were absent from the live SQL schema. The decoder indexed table 15, but the schema had only 13 tables. The same stale schema also lacked inspection count, pressure measurement and optional text kinds.

The more recent held source at /Users/ueli/.lv/o/3f08/s/main contains all 19 tables in the expected order, the prior inspection fields and all five Method 2 Level 1 kinds. The live preimage was checked before restoring the schema; SHA-256 79162b28678777fc5614f6ec61d10b4f0ebfbbe6ce59e2bed6322bf3c11ae10d to fff15b33103b416a02ada9c8ae1f50b5aba75e20263483af54f0fb86c46d1776. This is a captured source comparison and does not establish why the file reverted.

Owning suite run 20261213T101928941Z-1551-en786f passed 54 tests and 335 assertions, including independent SQLite schema extent, exact numeric words and Method 2 evidence roundtrip. No native run was started.
