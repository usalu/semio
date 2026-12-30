# Rust GAEB X86 codec

The Rust codec reads and writes GAEB DA XML 3.4 orders using the browser order schema. It validates priced positions, group subtotals, bill totals, and VAT allocations, including inherited VAT rates. It keeps contract details and the GAEB file date during a bill revision. An unchanged bill returns the original bytes. A bill revision requires the codec to reproduce those bytes before applying the edit, which keeps foreign layout and fields safe.

The GAEB Rust suite passed 22 tests. The browser GAEB order suite passed five tests. Rust decoded the browser's inherited VAT example, reproduced mixed and single VAT files byte for byte, and revised a browser-generated companion containing unusual IEEE number values. The native mixed, single and companion files passed the official GAEB DA XML 3.4 DA86 schema using xmllint.

The repo launcher reported an installed contract mismatch while another reinstall was running. Verification used the approved standalone Cargo fallback with the pinned Rust compiler and generated outputs under this ticket.
