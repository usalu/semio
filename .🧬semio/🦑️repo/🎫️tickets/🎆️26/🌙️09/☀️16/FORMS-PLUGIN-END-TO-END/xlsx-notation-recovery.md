# XLSX notation recovery

The live formula owner unconditionally mounts and reexports notation in host and Wasip2 configurations. Live SHA 6a93e1b828ff7a909b3274eb50d09455cc0922be5043c38e4a0488fe19bd367f differs from sealed ef325f3ffc51 SHA 5e7391776f177feabbe61b93efe69353b15f5655dfeb731c8a4d2619a7593922, which did not declare the module (20261227T100031254Z-80621-mfhgzt).

Signed g1-m11 returned that exact live importer and notation module SHA f8d29aa3162806d2ecb418d6556b2c9e1045a191d51909a87b3665a7bf0f8333 (20261227T100141417Z-82451-3kqfzp). The module includes names.tsv, also read from m11, SHA 64af6ce31a9066aa775c650cc37fb00373ce0c367e99d1d81b2b100a57c6a44c (20261227T100207152Z-83359-6icnrx). Both absent files were created exclusively after rechecking the live importer and both byte hashes (20261227T100230828Z-84048-3o64k8). No Cargo or build was run. The updated vocabulary source budget requires a fresh scoped check.
