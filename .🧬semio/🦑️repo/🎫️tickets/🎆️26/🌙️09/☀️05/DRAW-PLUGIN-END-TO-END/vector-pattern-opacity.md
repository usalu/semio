# Borrowed vector pattern opacity

The neutral Rust and TypeScript vector pattern descriptors carry optional opacity, and the Draw adapters project it as an optional scalar while continuing to lend the original asset key. The neutral admission contract records the [0,1] range. Shared fixture cases cover a partial-opacity fill and zero-opacity stroke; omission is separately asserted in both languages and the native tests retain pointer identity assertions.

The TypeScript adapter test passed with Bun and the existing Three.js affine oracle: receipt `20270101T064558877Z-6558-qj0it8`. Native tests were not run because no heavy builds were authorized. Exact production files are `🧰️framework/🔨️modules/🚪️io/🔌️ports/🧩️admission/🧵️vector/{🔣️.json,🦀️.rs,🟦️.ts}` and `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧵️vector/{🦀️.rs,🟦️.ts}`. Layout pattern consumers already use wildcard destructures.
