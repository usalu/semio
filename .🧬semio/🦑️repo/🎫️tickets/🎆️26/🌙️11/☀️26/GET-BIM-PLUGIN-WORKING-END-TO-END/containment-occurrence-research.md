# Containment Occurrence Receipts

The House IFC contains deferred spatial containment relationships #4131–4135. The third storey relationship includes eleven annotation products, and the building relationship contains grid #3400 in building #479.

The ticket-private `🗑️generated/ifc-containment-occurrence.rs` stages scoped annotation and grid receipt capture. Annotation capture obtains the typed product frontier and matches its authored storey key against the storey inventory one byte at a time, then checks the corresponding graph-issued storey receipt. Grid capture validates its typed product frontier and the single supported building receipt. Receipt reads validate the bound snapshot, graph nonce, product entity type and spatial host type. The graph-issued product ID is a monotonic position in the graph and can be used to preserve emission order.

The staged module parses with rustfmt. It has not been type-checked, fixture-run, or generalized to all product families. The single-building limitation follows the existing grid product writer. The other physical product families need equivalent typed proof implementations and a sealed shared capture abstraction before claiming all containment occurrences are covered.

## Hosted components

A private extension stages typed sanitary, furniture, casework and light product capture. It cross-checks the source-scoped component body and its graph placement against the completed authored-storey owner before sealing each occurrence. Two owner-local accessors are required. The extension and accessors passed rustfmt parsing; they have not been type-checked or fixture-run.
