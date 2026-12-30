# Wasm and limits import recovery

Read-only source closure 20261227T035842656Z-5184-iy2qnf found missing wasm reuse and limits reference/judge modules. Signed g1-m14 reads identified caller digests b1e65d6d62e51271ba4ed1a5c6508303f5140a0905c5c046439222f0106a35a1 and e18804f66fe3cc967705d634f46547f6cbe3949541c20bb1aa8903a020bf0dfd, exactly matching local callers.

After rechecking callers and peer byte hashes, exclusive create 20261227T040020565Z-8845-ygdhvj restored only:

- 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/♻️reuse/🟦️.ts: a605b54d01329eabb6e95606a2962fec4d3ce8b38d4f7379aaa7183fd9d5b8dc
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🔗️references/🟦️.ts: f441c74503110e6c0f506df17e50ac7f85e640fbbd156b37c0d656659769d5af
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/⚖️judge/🟦️.ts: b23809d591d23d36200bfaa3d628a1360dd1c92aa1c870a767a17fdbb2f87669

Each recovered module imported in 20261227T040035122Z-9704-buwow2 and both original callers imported in 20261227T040130671Z-11543-fo7z21. Neutral Wasm shaping and limit comparisons and an independent Ajv manifest check passed in 20261227T040122050Z-11285-fqy4zi. No native build ran.
