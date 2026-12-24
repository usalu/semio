# Composed imports: `deserializer_entry_composed`

**Not compiled yet, law tests not run.** The coordinator runs them after `semio-os-io` compiles.

Where: `🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/🧭️io-mechanism/🦀️.rs`, region `🔖️Composed` (from about line 945; constructor at line 1055). Same module as `deserializer_entry` (`semio_os_kernel::io::io_mechanism`).
Law test: `🚪️io/🧪️tests/🔬️io-mechanism-laws/🦀️.rs`, `a_composed_deserializer_emits_the_carrier_its_serializer_reads` (also a complete minimal implementation).

## Signatures

```rust
pub struct ComposedMember { pub slot: String, pub child_id: String, pub reference: ArtifactRef, pub schema: String, pub pack: Vec<u8> }
impl ComposedMember {
    pub fn encode<C: ArtifactNativeSnapshot>(slot: &str, child_id: &str, reference: &ArtifactRef, schema: &str, content: &C, control: &mut IoRunControl<'_, '_>) -> Result<Self, IoError>;
}
pub struct ComposedSnapshot<S> { pub parent_id: String, pub parent: S, pub members: Vec<ComposedMember> }
pub trait ComposedDeserializer<S> {
    const FROM: Dialect;
    const INTO: Dialect;          // the native dialect; there is no `own` argument on the constructor
    const FIDELITY: IoFidelity;
    const CONFORMANCE: Option<fn(&S) -> Vec<Diagnostic>> = None;
    fn sniff(payload: &IoPayload) -> impl Future<Output = Confidence> + Send;   // default: None
    fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> impl Future<Output = IoResult<ComposedSnapshot<S>>>;
}
pub fn deserializer_entry_composed<S: ArtifactPack + ArtifactNativeSnapshot + ArtifactCompositionFields, T: ComposedDeserializer<S>>() -> IoEntry;
```

## Rules the row enforces

- Members must be exactly the children the parent declares (`#[child]` fields): a missing, duplicate or undeclared member, or a `reference` differing from the child handle's target, is a typed error.
- `parent_id` must be nonempty when there are members.
- No members: the payload is the plain parent pack. Otherwise: a head carrier (parent pack, empty parent history, one genesis envelope per member).
- `ArtifactCompositionFields` comes with `#[derive(ArtifactSchema)]`.
- `S` must be pack-native. There is no `_text` variant. Members are direct children only (no member of a member).
- `schema` is the document schema stamped into the member's envelope history (cad's spatial archive uses `"stdio.semio"` for semio children).

## Example

```rust
impl ComposedDeserializer<FlowSnapshot> for FlowFromHub {
    const FROM: Dialect = HUB_FLOW;
    const INTO: Dialect = FLOW_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Semantic;

    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<ComposedSnapshot<FlowSnapshot>> {
        let content: SemioFlowSnapshot = decode_hub(payload, control)?;          // your hub decode
        let child = flow_content_child(&content);                                // your ArtifactChild handle
        let parent = FlowSnapshot { schema: FLOW_SCHEMA.into(), content: child.clone() };
        let member = ComposedMember::encode("content", &child.child_id, &child.target, "stdio.semio", &content, control)?;
        Ok(IoOutcome::clean(ComposedSnapshot { parent_id: "flow".into(), parent, members: vec![member] }))
    }
}
// row: deserializer_entry_composed::<FlowSnapshot, FlowFromHub>()
```

The slot name is the camelCase field name of the `#[child]` field. The example's names are placeholders; take the real ones from your artifact.
