# Document archive application receipt schema

Restored the missing JSON schema backing the existing worker wire decoder. The request contract comes from the live typed producer and consumer, with receipt extent aligned to the verified response branch. Only applied and unavailable are accepted. Document and client are required, space is optional, malformed extra fields are refused, and receipt IDs range from one through the largest safe JavaScript integer. The existing worker identity parsers still own the exact UTF-8 limits and canonical client UUID representation.

The test first reproduced the absent import. The live Pack encoder and decoder then passed all 15 focused cases and 32 assertions. Ajv independently agreed on the 14 neutral structural vectors. The extra byte case checked both owner fields against Node’s byte length function, including a string whose code point count fits the structural schema but whose UTF-8 extent exceeds the wire limit. Run `20261228T175335014Z-90791-g5y5ag`.

This checks wire acceptance and refusal. The live receive branch still matches the open client before forwarding to the one-shot ledger. Browser mounting and native release acceptance are separate.
