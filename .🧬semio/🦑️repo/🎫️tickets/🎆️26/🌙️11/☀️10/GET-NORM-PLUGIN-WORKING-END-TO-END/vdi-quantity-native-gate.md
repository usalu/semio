# VDI 3805 Native Gate

The managed native editor check 20261213T220759884Z-896-o9yfh4 reached the model and failed because its SQLite quantity writer omitted four existing quantity enum members. Its reader and SQL CHECK also omitted them. The canonical enum provides camelCase keys `energyPerArea`, `powerPerPerson`, `fanPower` and `massPerArea`; all three SQLite owners now carry these keys.

Independent Python sqlite3 witness `vdi-quantity-sqlite-oracle.py` checks all 24 native enum variants, verifies exact writer/reader inverses and executes the actual SQL schema with every key. It failed before the writer repair and failed again against the stale real SQL CHECK, then passed all 24 at 20261213T221032749Z-5510-6zfel6. Native editor check is resubmitted and awaiting its lane; no editor or runtime success is claimed yet.

The repo cargo launcher refreshed the VDI lock. Its resulting bytes match the existing lost archive exactly: SHA-256 `d6b2939d30f3d47edcfd318e9f0cae5cd9de9a8a822f5a36c83c49d425efcd45`, 635 matching packages. That lost version was preserved privately; no claim is made about immediately pre-refresh bytes.

After the quantity fix, native run 20261213T221131653Z-4853-iu98di reached mutations and exposed a missing `change-product-records` protocol tag. The exact lost archive contains precisely the two missing lines and declares tag 19; restored guarded bytes SHA-256 `2b60943764b8c863b0e72609c5962c64efee59c08357edf2c2cbccee06634f0f`. Independent sqlite uniqueness/completeness oracle `vdi-mutation-tags-oracle.py` failed first and passed all 20 tags at 20261213T221301351Z-7469-mq23ko. The corrected editor check is queued, not yet complete.

The full VDI3805 native editor check passed after both repairs, run 20261213T221618773Z-7574-85js8s (exit 0). The offline locked editor integration target is now queued separately. The expanded SQLite oracle also rejects unknown quantity strings (20261213T221154015Z-6604-osl2ck).

The full VDI SQLite suite passed 112/112 after adjusting the two neutral schema-byte fixtures and corresponding assertion to 10367, the prior 10309 plus the measured 58-byte DDL delta (20261213T221917397Z-14310-zg9byz). The native editor integration test compile then found the product list delta doc preceding its serde attributes, bypassing the list-delta macro’s matched serde parity branch; moved that unchanged doc below the attributes, matching the neighboring geometry delta. Offline integration is resubmitted.

After source-owned defaults, identity seeding, fixture arena and bilingual schema metadata corrections, the actual offline locked VDI editor integration rerun passed all 51 tests (20261213T225642330Z-43982-iv4zyc). All five previously failing cases passed, including history-edit end-to-end. This is native editor/runtime evidence and does not establish a published manufacturer catalogue import; see VDI3805-PUBLISHED-ENVELOPE-SCOPE.md.
