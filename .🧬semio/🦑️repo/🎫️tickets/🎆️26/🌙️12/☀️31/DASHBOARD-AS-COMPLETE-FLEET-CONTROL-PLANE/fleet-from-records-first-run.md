# The fleet from its records alone, 31 December 2026, first run of the staged rules

Made with the Python check of the module `🩻️fleet-facts`, not yet with the Rust reader. No machine was asked. The last list shows how many usable machines run which version. Script: `real-verdicts.py`; it reads the stage, not live.

```
g1-m01    silent    silent            13.9 d  disk    5 GiB  mem -        waits   -  - behind=False
g1-m02    limited   limited            2 min  disk    7 GiB  mem calm     waits   0  79e6f5ba behind=False
g1-m03    limited   limited            0 min  disk    5 GiB  mem guard    waits   2  c4eded2e behind=True
g1-m04    silent    silent             9.8 d  disk    - GiB  mem -        waits   -  - behind=False
g1-m05    silent    silent             8.5 d  disk    - GiB  mem -        waits   -  - behind=False
g1-m06    limited   limited            1 min  disk   10 GiB  mem calm     waits   0  0b682b4f behind=False
g1-m07    limited   limited            2 min  disk   20 GiB  mem guard    waits   0  031801d0 behind=False
g1-m08    not_ready not-ready          0 min  disk   39 GiB  mem calm     waits   -  f9117a98 behind=False
g1-m09    unknown   no-ready-record        -  disk    - GiB  mem -        waits   -  - behind=False
g1-m10    limited   limited            1 min  disk   30 GiB  mem calm     waits   8  031801d0 behind=False
g1-m11    limited   limited            0 min  disk   24 GiB  mem calm     waits   0  9a44fbc0 behind=False
g1-m12    silent    silent             8.8 d  disk   21 GiB  mem -        waits   -  - behind=False
g1-m13    silent    silent             7.1 d  disk    - GiB  mem -        waits   -  - behind=False
g1-m14    limited   limited            0 min  disk   38 GiB  mem calm     waits   0  031801d0 behind=False
g1-m15    limited   limited            1 min  disk   22 GiB  mem calm     waits   2  8f72b61f behind=False
g1-m16    limited   limited            1 min  disk   13 GiB  mem calm     waits   1  031801d0 behind=False
g1-m17    limited   limited            2 min  disk   35 GiB  mem calm     waits   0  e610ca7c behind=False
g1-m18    limited   limited            1 min  disk   21 GiB  mem calm     waits   0  03796374 behind=False
g1-m19    silent    silent            22.3 d  disk    - GiB  mem -        waits   -  - behind=False
g1-m20    limited   limited            1 min  disk    9 GiB  mem calm     waits   0  1aba9a7f behind=False
g1-m21    limited   limited            1 min  disk   80 GiB  mem calm     waits   0  031801d0 behind=False
g1-m22    limited   limited            1 min  disk   32 GiB  mem calm     waits   0  33be0e1b behind=False
g1-server unknown   no-ready-record        -  disk   30 GiB  mem calm     waits   -  4a3fc10b behind=True
{'silent': 6, 'limited': 14, 'not_ready': 1, 'unknown': 2} silentAfter min 10.0 {'79e6f5ba': 1, 'c4eded2e': 1, '0b682b4f': 1, '031801d0': 5, '9a44fbc0': 1, '8f72b61f': 1, 'e610ca7c': 1, '03796374': 1, '1aba9a7f': 1, '33be0e1b': 1} 0.17 s
```

Seen: g1-m01 and g1-m12 have an old readiness record, but their machine record is fresh: the Mac runs, its readiness program does not. The rule is being changed to say so.
