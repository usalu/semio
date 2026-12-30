# Single choice and Other: control integration seam

The existing browser-local owner can retain an opaque full semantic JSON value, but its callers currently do not agree on that value or key. In answering/🖼️render, a menu or segmented select emits selectRef and publishes either an option reference or the special Other token; only after the native Other selection publishes does the Other text node exist, with a separate other operation and blur-retained text. In InputView both take/note and SelectView edit/take use record.key in their distinct pending keys. input.draftTarget changes the in-memory draft lane, not the persisted key. Control-port inputGeneration only adds a token to the selected binding; it neither joins the two keys nor translates their values. Native witness accepts complete text or resolved selectRef, and clears the old generation for partial Other operations. Consequently merely adding a marker cannot provide composite durability. An old Other text handover also belongs to its separate control and can be offered again if that node remounts on a later Other selection; this is a source-level risk, not a reproduced browser failure.

## Proposed typed contract

A schema-owned semantic draft group, rendered around the controls, should identify one stable producer-authored target and one authoritative complete published value, with its single command binding. Both select and text members refer to that group and supply typed transformations rather than special-casing Forms in the renderer. The producer describes which opaque complete value each option selects and how a text edit updates the selected branch. A future concrete schema could expose these concepts as:

```ts
type SemanticDraftGroup = { target: string; published: UiValue; command: ActionBinding; encoding: SemanticDraftEncoding };
type SemanticDraftMember = { target: string; role: "choice" | "text" };
```

The type is a proposal, not an existing API. SemanticDraftEncoding must be a closed, schema-defined transformation with no arbitrary code. It must support the neutral Forms draft schema: {choiceRef} or {other}; it must define the option-to-value mapping for each current option and the editable text branch. A node-level group owner must survive absence and remount of its text child. Its durable key contains verified principal, document, window and semantic target; it does not contain either control node key. A local profile remains explicitly local; unresolved authority provides no persistent key.

```mermaid
flowchart LR
  S[Choice control] -->|complete value| G[One semantic group owner]
  T[Other text control] -->|complete value| G
  G -->|synchronous intent and generation| J[Existing scoped journal]
  J -->|complete replay after reload| C[One native command]
  C -->|resolved accepted value and generation| W[Committed window shelf]
  W -->|exact owner and generation receipt| J
```

Each explicit edit supersedes the earlier group intent synchronously, including return to the last publication. The command carries the entire group value with a generation and validates the current question, allowOther, exact current option reference, and resulting accepted answer before publishing proof. A prior proof cannot retire the newer group intent. The committed shelf receipt must include the same principal/document/window/question/generation; acceptance or a rendered publication is insufficient. Editing must continue while a previous command is in flight, with one ordered group lane and a replay that does not require the Other text child to have mounted. Two browser documents and principals remain isolated. The existing journal tracks only eight prior bases; a complete protocol must define safe conflict behavior after that bounded history is exceeded rather than claiming arbitrary edit sequences are durable.

## Exact bytes and tested subset

The native answer path serializes the accepted semantic answer and checks raw.len() against 900,000 bytes, plus a separate 960,000-byte aggregate limit. A complete answer codec must preserve both checks after decoding and before recording proof. JavaScript string length is not a byte count and quotes/control characters require JSON escaping; the browser may use a matching canonical serializer and TextEncoder for immediate feedback, but native serialization remains authoritative. LocalStorage quota failure must remain observable; the current journal catches and logs setItem errors, so it does not prove a large-draft handover succeeded.

The standalone ticket test single-draft-journal.test.ts drives the actual existing pending-input owner with one opaque JSON group key. It checks choice → Other → text and Other → choice, two fresh owners/reloads, wrong receipt followed by exact receipt, separate document isolation, and Ajv validation. A separate byte oracle compares TextEncoder with Buffer.byteLength at 900,000 and 900,001 bytes and for escaped Unicode. Together with the schema cases this passed 14/14 in run 20261229T151250497Z-45733-m9adtq. These are owner and schema tests, not mounted composite UI, native command, native serializer or durable shelf tests. No production opt-in, command change, manifest or lock change was made.
