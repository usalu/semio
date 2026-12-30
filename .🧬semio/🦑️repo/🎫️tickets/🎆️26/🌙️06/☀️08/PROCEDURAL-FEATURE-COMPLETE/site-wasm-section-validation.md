# Finished browser Wasm section validation

The site removes named debug sections after the owner has finished wasm-bindgen. The former reader accepted malformed section sizes wider than the Wasm u32 field and allowed custom name reads to cross their section boundary. Its decoder also interpreted a leading UTF-8 BOM as an instruction to discard that character, so a valid custom section whose name was U+FEFF followed by `name` was incorrectly stripped.

The section reader now bounds each u32 by both its encoded width and its containing buffer. Custom names must be fully contained, decode as UTF-8 and match a debug section name exactly. The neutral corpus covers the malformed boundaries, invalid UTF-8, padded valid u32 and the distinct BOM-prefixed name. The independent WebAssembly engine validates the acceptance cases, rejects malformed fixtures, checks the retained custom names and executes the original exported addition. The regression moved from five failures to nine passes, receipts `20261227T083507769Z-4117-5a57nt` and `20261227T083531752Z-5047-0ysq54`.

This changes final site staging only. The owned engine package and pre-bindgen custom sections stay under their existing build policies. See [the bindgen feasibility audit](flow-bindgen-section-feasibility.md) for descriptor metadata constraints.
