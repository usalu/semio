# Three-view worker verification, 26 December

The batch uses one query for all available cells, returns individual missing or failed cells and shared analyses, and applies document font metrics on the client. It caches clip sample calculations per worker. Repeated clip responses still transfer text-only framing samples on every frame; this is a transport cost and a subsequent optimization opportunity.

`sheet-worker-parity.mjs` passed through repo and Bun. It structured-clones messages and compares all three pose scenes, SVGs and framing windows with the synchronous pipeline, and checks a deliberately failed front alongside an unavailable plan and a ready elevation. It also checks all three clip windows with flow and confirms identical query metadata. The scoped worker/client typecheck passed. This is preservation testing against the existing implementation, not an independent third-party geometry oracle. Browser integration and release verification are separate.
