# OCR page custody and mounted command draft

Ticket-only prerequisite. This is a typed, serializable draft and executable model; no recognition service, raster producer or production command has been mounted. The token is an assertion to compare against live original authority, not a credential and not proof that its fields were produced by the actor.

## Source anchors and ownership

- The exact existing operation context is `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/🪪️operation-contexts/🦀️.rs:8-18`: app instance u32, parent document id String, operation id and generation u64, canonical base revision [u8;32], retained grant and authoring seed. The retained capture also carries the canonical revision in `👷️job/🎯️completion-and-owned-context/🦀️.rs:269-276`. Mint/capture the token from those owners, never from untrusted worker fields.
- `📃️page-model/🦀️.rs:15-30` exposes inherited media/crop boxes, rotation, UserUnit and content, but no independent page ID. The page index is valid only under the exact captured canonical revision and document/actor scope. The token includes the resolved geometry and actual raster dimensions/affine: exact equality with the source-owned record makes a separate page hash unnecessary for this first slice.
- `✏️editor/🦀️.rs:38-47` declares typed `Pdf17EditorCommand`; the action roster starts at 104. Its `OpText`/binary codecs at 52–102 use derived named records and binary variant ordinals. The matching generic PDF kit roster also lives in `✏️editor/🧰️kit/🧾️pdf17/🦀️.rs`. Mounting new variants requires both editor/kit action declarations, the native command schema and exhaustive command/codec handling; adding an action name alone is not sufficient. The raw command ceiling is 524,288 bytes at editor line 126.

## Draft wire contracts

`ocr-custody.schema.json` specifies the token; `ocr-custody.d.ts` supplies the exact TypeScript structure, and `ocr-custody.mjs` is a ticket-local dependency-free validator. The 32 revision octets are an exact array of bytes. Operation and generation serialize as canonical unsigned decimal strings, so adjacent values above 2^62 round-trip in JavaScript; they must parse exactly into native u64 with overflow and leading-zero refusal. This is a proposed JSON representation, not a claim that the existing native DSL derives it automatically.

The resolved crop box, media box, rotation, UserUnit, pixel extent and six-number pixel→page affine bind the page result to the raster that was actually produced. The contract admits rotations 0/90/180/270 in this first slice, finite ordered boxes, finite positive UserUnit, finite nonsingular affine, and nonzero integer dimensions with at most 40,000,000 pixels. The latter is a candidate rounded-pixel cap modeled on `PNG_PIXEL_LIMIT`; the existing export checks the unrounded frame product, so it is not proof of identical edge behavior. Bounded work/memory grants still apply independently.

Capture has two phases: at Begin, bind original actor, operation, revision and page; after rasterization finishes, the same owner seals actual raster dimensions and its computed affine into the complete token. Only this sealed record may accompany worker results. At Apply, the actor compares all fields against its owned sealed record and verifies the original operation is still live/current, the retained snapshot revision is still current, and the same page still resolves. Do not compare a worker claim with another worker claim. Canonicalize signed zero consistently; reject nonfinite/overflowed coordinates before serialization. The encoder must define a canonical f64 comparison/encoding before production, including round-trip tests.

`ocr-command.schema.json` is the proposed externally visible command union:
- `ocr-begin { page, language }`: page is zero-based; language must be explicitly `en` or `de`. The scheduler issues operation identity and snapshot read authority.
- `ocr-apply { custody, proposal }`: proposal is a nonzero exact u64 decimal ID for a retained, actor-owned, reviewed word proposal. It is an opaque reference, not the words/raster themselves. The actor validates the proposal belongs to the exact sealed token and consumes/commits it once.

The proposal store/handle and issuance API are **not established existing interfaces**. This command schema intentionally cannot be mounted until those types and typed binary/DSL codec shapes are implemented and tested. Nonzero proposal/operation range and full identity validation are semantic requirements beyond the AJV shape. Cancellation is a framework operation action using the real issued ID/generation, not a fabricated OCR command. Actor incarnation and user/session authority are checked through the original bound scope, not asserted by the serialized token.

## Concrete integration shape

Add schema-first definitions for `OcrPageCustody`, `OcrBegin` and `OcrApply`; generate/implement native record and browser codecs using the repository's existing interfaces. Extend the editor's typed command enum and kit registration, and route Begin/Apply through retained work while keeping page-content mutations in one admitted transaction. Do not pass an arbitrary JSON blob through `PageEdit.payload`: `🖱️object-edits/🦀️.rs:14-15` only serializes its fixed action argument fields and discards unlisted metadata. Verify whether the present DslEnum derive accepts nested typed records before choosing nested versus schema-equivalent flattened command fields; no such support is assumed here. Match and deny invalid enum variants/unknown fields on both codecs, and enforce the existing command cap.

## Checks and limits

- Sixteen neutral source-mismatch, geometry and u64 vectors pass the dependency-free draft validator and the independently written Python semantic oracle. The adjacent operation/generation values are above 2^62. AJV independently validates sixteen shape cases, including malformed canonical decimal and nonpositive unit.
- Eight command shape cases pass AJV; semantic u64 overflow, source ownership, proposal lookup, affine equivalence and atomic revision checking require the real actor and cannot be established by JSON Schema.
- No product files changed. No runtime, decoder, raster or transaction was exercised; the supplied TypeScript declaration and JavaScript implementation are ticket-only review artifacts and must not be mistaken for mounted ownership. Native round-trip, normalized float handling, same-scope recheck and two-client stale-result tests remain necessary.
