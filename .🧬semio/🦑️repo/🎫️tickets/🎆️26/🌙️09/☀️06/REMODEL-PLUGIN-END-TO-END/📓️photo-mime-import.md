# Photo MIME import

Browser file MIME can be empty, generic, or inconsistent with the file. Photo preparation now selects JPEG from its byte signature, otherwise validates through the PNG decoder, and labels retained originals with the decoded format. PNG alpha metadata is likewise identified from bytes. The regression exercises both formats with empty, generic, and mismatched MIME labels using existing JPEG and libvips PNG fixtures.

WebP browser normalization was not added: decoding untrusted dimensions at the browser boundary before the engine admission checks and losing capture metadata would weaken the existing bounded import contract.

The repository test-file runner was started for the image unit suite; it timed out after 300 seconds without a verdict. Blocker g1-m01-43 records the runner friction.
