# Existing Pages browser smoke

The local Pages checkout was served on loopback with the managed receipt-verifying server. Its 204-file receipt SHA-256 was `cf26f14302db309cc4971790ce8f4c1369b5b691e892b250e441da5a734f7bb8`. The current checkout was used read-only. This receipt predates the new XLSX changes.

The managed browser opened the XLSX shell, seated English, closed settings, imported an independently generated Transitional workbook and found the Data worksheet in the workbook tree. Run `20261229T153726604Z-36909-xnhvv4` exited 0. The loopback server logged 49 HTTP 200 responses and 32,275,134 transferred bytes. The browser package split delivered 27,734,128 bytes of precompressed Wasm and the renderer bundle transferred 2,853,360 bytes. These counts cover this local cold boot and simple workbook import, not the public CDN or a source-current candidate.

The smoke used `xlsx-existing-pages-smoke.ts`. Production qualification still depends on the new native component, the receipt-pinned browser matrix and the managed Pages promotion.
