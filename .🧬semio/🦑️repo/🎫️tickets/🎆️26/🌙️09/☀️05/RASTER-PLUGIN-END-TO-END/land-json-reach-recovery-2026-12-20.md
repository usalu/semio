# Land JSON Reach Recovery

The gate imported a missing `landJsonReachV1` module. The absent source was restored exclusively from g1-m02 after byte-length and SHA-256 verification (3,891 bytes; c00c6e813d62eafea9d381076f05020e111809b7e2cff869b3f87749571ff243). Its imports are supplied by the live tree; the alternative g1-m03 version required a missing resolver export.

Bun dynamically imported both the restored module (run 20261220T100913916Z-26743-ymh5xp) and its gate consumer (run 20261220T100922032Z-26999-o4s4b3). A neutral fixture and SQLite JSON oracle checked the missing-member result (run 20261220T100952923Z-28192-uc8i2n, one test passed). No competing build was started.
