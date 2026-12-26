# Import Document traps: `wasm trap: out of bounds memory access` (2026-12-24, about 21:00)

## Steps (same on 6177 and 6185, fresh storage)
1. Load the page, Actions › Add Layer › Pixel › Execute.
2. File › Export Document; the bytes are kept in the page (no file on disk: the download is captured).
3. Wipe the site's storage, reload.
4. File › Import Document with those bytes → after some seconds "Plugin Recovery".

| Site | Archive | Content | Result |
| --- | ---: | --- | --- |
| 6177 (version 1 line, component without today's changes) | 1,049,738 B | demo "Background" 512² + one empty pixel layer | **trap** |
| 6185 (version 2) | 869 B | one empty pixel layer | **trap** |
| 6185 (version 2) | 2,870 B | one layer, three strokes, one erase | **trap** |

So it is not the content and not today's loading changes. The stack has 41 wasm frames, all different (no repetition), and ends in the JS caller: not a deep recursion. No file path exists to hand over; the steps above recreate the archive.

## Trap stacks (innermost first; `function:offset`)

6185, wasm module `299524d2`:
55193:0x2276906 55548:0x22a438a 51831:0x1f36ac2 51682:0x1f1cd16 54602:0x21f7314 57530:0x23da5fa 57526:0x23d99a4 57525:0x23d98b2 57674:0x23f2342 63472:0x2574428 23444:0x11420a9 2594:0x4f2a4a 2864:0x52ebf4 8852:0x8345ff 3022:0x53f3e2 5816:0x633604 3026:0x53f916 7879:0x73a229 11815:0x9d3464 10501:0x92249f 6091:0x669944 10068:0x8e451f 8846:0x832be8 10060:0x8e33a8 8961:0x855d8d 8960:0x855620 7952:0x78f57c 8075:0x7b4076 3940:0x58e181 10011:0x8da9e1 11523:0x9b16ad 4116:0x5a6f19 13448:0xaf0cb5 6364:0x6976e7 4156:0x5a8f55 13632:0xb08ac8 340743:0x7f74568 340714:0x7f7398b 340718:0x7f73b5e 13542:0xaf8bf3 3897:0x58c1f4

6177, wasm module `29ae5f3a`:
55939:0x22c81ce 56411:0x230abf9 51766:0x1f363cc 51617:0x1f1c620 56143:0x22daf96 65809:0x267cfee 65805:0x267c398 65804:0x267c2a6 66026:0x2697738 64381:0x25c69a0 21342:0x1070694 5461:0x659945 5608:0x67f804 9355:0x841678 5771:0x690298 6158:0x6bdbee 5777:0x6907e8 8144:0x7cba1e 14287:0xbf2418 3621:0x58b78f 13759:0xb9638b 9349:0x83fc61 13752:0xb952dc 9468:0x8636de 9467:0x862f71 10994:0x954510 11128:0x9797ec 11792:0xa60d6e 13725:0xb8f0c7 12866:0xad5165 4995:0x625f44 5952:0x6ab981 13121:0xb3e576 9851:0x890a27 5431:0x655309 343809:0x7f7b55c 343780:0x7f7a97f 343784:0x7f7ab52 5395:0x64de10 6540:0x71850b
