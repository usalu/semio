# Pending WebP preview

The file-open path previously recognized only PNG and JPEG for an early pending preview. It now recognizes WebP MIME and suffix, and sniffs a generic file for a RIFF/WEBP header in parallel with reading. A late sniff checks import lifetime, cancellation, owner validity and whether a preview already exists before showing one. Completed data URLs also include WebP.

The renderer long-configuration focused verifier 🐍️verify-webp-preview.py passed eight cases, including known type, uppercase suffix, generic header, unrelated bytes, completion, owner retirement, cancellation and pending-read cancellation. Repository test-file and typecheck requests remained in the host capacity queue at report time.
