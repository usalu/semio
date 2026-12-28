# Source-cut-bound browser component demand

The production component demand request now requires the source-cut digest as its revision. The prepared service obtains it from its held cut; the retained service obtains it from its authenticated retained source facts. The Vite activation runtime sends the cut digest delivered through the authenticated cut channel. The demand service validates the closed schema and rejects a different valid digest with 409 before admitting a flight; a missing or malformed digest returns 400, and an ID outside the captured selection returns 404.

The original live invocation, retained ownership, selected-plan checks, cancellation, and post-production plan checks remain in force. After production, the existing activation path checks prepared products and scoped receipt source freshness and artifact hashes before treating the component as served. The response itself does not contain a module digest or a new generation receipt. The cut digest identifies source content, while the private service and captured selection identify its retained scope; it is not an independently issued successor epoch.

The selected IDs and Vite routes remain fixed to the existing cut. This change does not add a future owner issuer, new-ID discovery, module route, or predecessor retirement protocol. A still-live old owner can continue serving its own revision until that owner closes; a request for the old revision to the new owner's service is rejected.

Direct verification used the actual transport and Vite client. Seven authored test bodies passed, including child requests, shared flights, stale and outside requests, cancellation, closure order and owner-copy rejection. The language-neutral request cases also passed against independent Ajv and the actual authenticated loopback transport; cancellation of the last reader was exercised. Six changed TypeScript sources parsed. No full build or real WGPU browser integration was run.

