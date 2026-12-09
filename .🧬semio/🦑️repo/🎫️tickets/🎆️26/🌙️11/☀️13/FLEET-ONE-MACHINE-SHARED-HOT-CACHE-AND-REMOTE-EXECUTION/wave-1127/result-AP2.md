# AP2: AP1a not live, chained as AP1a2 after OV2a (12/07)

- AP1a is NOT live: its schema, batch, texts-of-AP1a and land/.ts hashes differ from its tree (live land/.ts, schema, batch still equal the AP1a bases; flow and texts moved on live since).
- Rebuilt (script /Users/ueli/semio-wave-sp/1207/AP2/build.py, git merge-file 3-way, no conflicts):
  - AP1a2 (`.../AP2/a`, after OV2a, 7 files; land/.ts based on OV2a's tree), AP1c2 (`.../AP2/c`, after AP1a2), AP1d2 (`.../AP2/d`, after AP1a2,AP1c2).
- Vanished `read-back` file: not moved by live; it is the NEW test file `land/tests/read-back/.ts` that AP1a creates (AP1c based on it). Precheck flagged it because AP1a is not live. Nothing to relocate; AP1c2/AP1d2 base it on AP1a2.
- Proof: an overlay is live+stage only, so the stage alone cannot import OV2a's new volume modules. Proof stage `.../AP2/pd` = OV2a tree + AP1a2 + AP1c2 + AP1d2 overrides: `repo stage test` of the read-back test = 3 pass, 0 fail, 19 expects (313 s). Stage `a` alone failed with a missing OV2a module (expected, OV2a not live).
- Queue: AP1c, AP1d removed; AP1a2, AP1c2, AP1d2 inserted after OV2a; OPS2e dep AP1a -> AP1a2. Precheck: AP1a2/AP1c2/AP1d2/OPS2e OK (AP1d2 title shortened).
- Not done: separate proof of the AP1a2 layer alone (only the full union was run).
