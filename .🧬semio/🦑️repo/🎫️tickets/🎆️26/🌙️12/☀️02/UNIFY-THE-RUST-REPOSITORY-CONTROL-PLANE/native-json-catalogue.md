# Native JSON catalogue performance

Seven alternating optimized process runs compared the previous Rust parser with the new implementation on keys from the real checkout. Median parsing of 225 ordered route keys fell from 1,675 to 473 microseconds. Parsing 1,642 ordered project names fell from 80,540 to 7,995 microseconds. These are parser timings. Startup, graph queries and filesystem work have separate costs.

The parser remembers the length of the sorted prefix, where binary search suffices to find a duplicate. It also checks the remaining unordered keys. Cancellation and work budgets still apply. The 384-entry fixture covers reordered keys, duplicate rejection and replacement against serde_json. The seven production JSON test targets passed 21 tests and the independent companion tree target passed 28. The companion laws target still references older ownership APIs.

The ticket retains the benchmark source in [benchmark-json-catalogues.py](benchmark-json-catalogues.py) and [measure-json-catalogue.rs](measure-json-catalogue.rs).
