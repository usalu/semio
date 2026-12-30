# Table cell pick fixture evidence

Signed g1-m14 and g1-m20 agree on fixture SHA 657d4af933803dab169d7e441096482a1bf6894088e8161ea8a752bf7404d6bb (902 bytes) and on importer SHA 92b87d2c651696fdba8106f4a5b8c759f6466853d74b0a65f352df5d90087078, matching live (20261227T104850468Z-53843-szp3hq, 20261227T104841297Z-53601-qfrf0h). Signed responses are staged under generated/table-cell-pick-g1-m14.json and table-cell-pick-g1-m20.json. The live fixture has not been written because a snapshot is capturing.

The m11 importer differs and its different fixture must not be used for this live owner (20261227T104815956Z-52490-8zx2sj).

After immutable capture 1095f7913775, the matching fixture was restored create-only with importer and both peer hashes rechecked. The resulting SHA matches, JSON contains 4 cases and 15 invalid cases, and the direct cfg(test) include resolves (20261227T104938563Z-56615-7wk0j6; 20261227T104943601Z-56752-tk2ssf). No Cargo or test-literal edits were made.
