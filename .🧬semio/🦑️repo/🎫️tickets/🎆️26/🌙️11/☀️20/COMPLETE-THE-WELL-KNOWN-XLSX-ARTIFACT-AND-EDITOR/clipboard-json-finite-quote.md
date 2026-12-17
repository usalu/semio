# JSON finite-number quotes

Flat isolated candidates and SHA-256 bases: `🗑️generated/json-finite-quote/inputs.json`, building on the value quote stage and piq scanner. No live or piq source was edited.

The root driver now quotes the genuine syntax-span transfer, finite-number birth, source octet reads, conversion, finite value acceptance, nonfinite refusal and paid finite-owner close. The exact syntax span remains held and the existing action rechecks original source and issuer before touching it. The quote preserves the real conversion selection: the bounded exact-operand fast path costs eight Work; the existing text fallback costs `128 + 2 * text.length` Work and remains an atomic operation. It is not replaced by a speculative cheap estimate. Syntax cancellation and nonfinite refusal are kept separate from successful acceptance. Nested owners remain gated.

A small standalone Rust regression compiled the actual piq ExactDecimal source and compared 30,015 available fast-path results bit-for-bit against the system decimal parser, including signed exponents, with additional edge cases. It passed. This does not execute the native effect, the staged quoted finite owner, the long atomic fallback or a complete JSON parse. A full composition and managed native typecheck remain required.
