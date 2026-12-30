# Strict archive witness

The strict load witness is minted in the document archive maintenance ladder only after the Inspect operation reaches replacement Ready following strict parent history decode, member ingress and member sealing. It records that operation, a monotonically increasing archive-admission epoch, document incarnation, installed Store generation and content revision, and child-content generation. The getter checks the same values against the live owner and checks parent scope and requested document ID. A new accepted archive load invalidates the epoch, including the folder-paged entry. Instance retirement destroys the owner.

The opaque witness lends no semantic coverage result. The future job must check the same operation and live owner on every turn, including after its Store probe returns all borrowed sources. The Inspect command itself does not attest that the instance is disposable; the renderer currently owns that lifecycle. The neutral lifecycle schema and fixture passed Ajv; native Rust tests have not been compiled or run.

The opaque live witness exposes its issuance epoch for detecting operation-ID reuse within the same retained instance. The number alone is not authority: the semantic job must revalidate the live operation-qualified getter and compare the captured epoch on every turn and after closure.
