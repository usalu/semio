# Native 0016 original-media kernel exports

Native 0016 passed the earlier Cargo lock authority failure and sealed cut `eb219bca4b490b999eefca77f9b4e38defbfa3b18916fa2e4b0ed46989dbf1e5`. It compiled the restored kernel enum and the corresponding JSON projection. At 08:38 CET the descriptor build stopped on Rust E0432 in the framework facade because the kernel root lacked `document_original` and `document_original_upload`. Both modules and their fixtures were present.

Run `20261213T073945302Z-63887-fgj3oi` compared retained and live path declarations. The two missing original-media exports were the only module declarations absent from the retained comparison. Run `20261213T074010661Z-64222-hddrxp` checked both live module files, inserted their two exact retained path declarations at the original location, and verified the resulting file. The previously restored effect variants and other live code were preserved. Fresh Native 0017 started on the ordinary prototype route at 08:40 CET.

Signed 0069 independently rebuilt the kernel on the correct original source under product lane `q825131`. Its terminal cause was a temporary compiler capacity refusal for `semio_framework_manifest_arg_schema`, wrapped in `OriginalAdmissionClosed` as the retry tried to enter its already failed resource owner. The next Signed source must include the restored exports. Running Native by itself also removes the competing compiler load observed in 0069.

## Actual Native retry

Native 0017 captured cut `0a1143a110c17500dd4508ffe4e23a10c646c4541144a35f24870d213312c2e3`. Run `20261213T074827790Z-70794-jbwuw7` observed newly compiled artifact records for the kernel, its JSON codec and the framework facade in source-owned product lane `qd8065e`. This passes the compilation boundary that failed in 0016. The descriptor and later mounted product phases are still in progress.
