# Sealed promotion rollback on Dec 30

The 04:39 UTC verification record shows a rollback with `reason=blocked` and `tested=null`. The preflight candidate’s `blocked.json` identifies the missing named export `observePersistentOwnedApfsV1` from the process native-build cleanup command module. The Darwin substrate partition imports it at line 12 for a new owned APFS parent repair path. At 04:43 UTC the cleanup module still exported `openPersistentNativeExistingImageV1` but the new observer was absent throughout the process native-build storage modules.

The exact records live under the repository implementation cache in `a5bdbc72e96cba0e/blocked.json` and `f4f42a1b35aea802/verifications.jsonl`. Read-only repo receipts are `20261230T044325579Z-64338-hwlo80` for the diagnostic, `20261230T044336340Z-67080-rwv02b` and `20261230T044352887Z-70865-w1kcw3` for the live provider, and `20261230T044312640Z-61531-cn48ck` for the setup diff.

Capacity status reads the latest verification attempt. Fleet sealed status reports the existing partition pointers, so its zero blocked count can coexist with the latest rollback. Disk remains in a separate hard recovery condition. At 04:42 UTC the warden recorded a completed hard recovery that freed 1.96 GiB and had begun another hard recovery. Neither compilation nor disk policy was changed.

Read-only claim queries exposed no named holder for either file. Both responses reported incomplete or stale claim data, so ownership is unconfirmed. The change belongs to the compiler substrate repair. No source was changed.

The 05:26 UTC capacity check confirmed a green sealed promotion at 05:21:46 UTC to digest `a6fc868abcb486374ac8482710af4b016787852c16a52d01ff4e0a54a482e756`, with zero live drift. Disk remained hard at 8,483,053,568 free bytes, with zero bytes freed in the latest hard collection. Read-only receipt `20261230T052615241Z-92763-ivdg8b`.
