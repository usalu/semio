# Block browser WebAssembly baseline

The first successful authenticated release cut e88c36510404 linked a 178,060,335-byte component. Its transpiled main core was 177,964,756 bytes. The code section held 163,486,816 bytes across 466,386 function bodies, with 162,805,601 body bytes. The data section held 13,339,895 bytes. The only custom section was the small producers record, so stripped debug data does not explain the size.

The authored Binaryen 130 size profile reduced the main core to 118,088,757 bytes, 33.6% smaller. The other cores were 1,092 and 436 bytes after optimization. These are native artifact sizes from the browser module receipt. The static-site Vite stage is configured to gzip component cores, and the final publisher packs local-storage payloads into bounded parts. Browser transfer sizes and startup time still require the real Chrome run.

The source assembly contains Block2D, Block3D, and Block5D in one component. The binary has no retained function names, so this measurement cannot assign the code to a particular editor, kit, or generic instantiation. The next size investigation needs recorded link attribution or a controlled profile with symbol names, against this publication baseline.
