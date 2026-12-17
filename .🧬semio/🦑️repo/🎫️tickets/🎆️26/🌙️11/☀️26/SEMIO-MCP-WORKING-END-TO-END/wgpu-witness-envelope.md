# Pure Command Witness Envelope

The canonical PureCommandRequest schema now permits an optional `expectedDocumentWitness` with version 1, exact ActorInstanceLifetime and a canonical decimal-u64 document incarnation. It rejects null, partial or unknown members, unsupported versions, zero lifetime generations, noncanonical decimals and overflow. The Rust value decoder applies the same checks; the field is omitted for existing constructors.

The native ProgramBridge encodes the typed request as the existing opaque Pack bytes of SPR PureCommand. Both the reactor command path and the composed-app direct preview path refuse a present witness before it can be treated as authority; the guest compare/admit primitive and commit guard are not connected. Existing unwitnessed routes remain usable. No target, census or separate witness query is published.

The browser React shell uses a separate versioned JSON AppCommand codec, not the native ProgramBridge preview method, which is native-only. That actual codec now explicitly rejects either witness spelling instead of silently discarding it. It does not encode or enforce this witness; browser parity remains unimplemented.

The neutral corpus covers absent, valid, partial, null, out-of-range and noncanonical inputs. The repository test-file run passed four schema, browser-codec and context tests with 44 assertions; Ajv is independent of the Rust decoder. A separate Python arithmetic oracle compared the schema's decimal-u64 expression with 10,009 boundary and sampled values and passed. Rust source parser checks passed. The added Rust value/roundtrip and fail-closed tests were not built or run; no native or browser end-to-end wire test ran.

Next, expose a bounded guest query only with exact host session binding, implement actual native and browser transport mapping and correlate the result, then wire witness comparison around each real stepped guest admission and revalidate at the actual transaction publication. Prove cancellation, owner replacement and dispatch races before removing the fail-closed guards or advertising targets.
