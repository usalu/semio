#![allow(dead_code)]
use std::collections::BTreeMap;
extern crate self as semio_plugin_decl_media;
extern crate self as semio_plugin_job;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TypedDownloadToken {
    receiver: u32,
    operation: u64,
    generation: u64,
    sequence: u32,
    attempt: u8,
}

type TypedOperationResultToken = TypedDownloadToken;
struct Fault;
enum FaultOrigin { Framework }
struct FaultCode;
impl FaultCode { fn new(_: &str) -> Self { Self } }
impl Fault { fn new(_: FaultOrigin, _: FaultCode, _: &str) -> Self { Self } }

#[derive(PartialEq, Eq)]
enum MountedTypedCommandFullOperationStage { AwaitingAck, Retiring }
#[derive(PartialEq, Eq)]
enum TypedOperationResultLane { Download }
enum UiDirtyScope { Full }
pub struct TypedOperationCompletionWitness { operation: u64, ui_scope: UiDirtyScope }
struct ResultPage { token: TypedOperationResultToken, lane: TypedOperationResultLane }
#[derive(Default)]
struct Ephemeral { presence: Vec<()>, transient: Vec<()> }
struct Output { media_export_handle: Option<()>, typed_download_origin: Option<TypedDownloadToken> }
enum ArtifactToolCompletionValue { Download(Result<Output, Fault>, Ephemeral) }
struct Operation {
    stage: MountedTypedCommandFullOperationStage,
    result_page: Option<ResultPage>,
    publication: Option<ArtifactToolCompletionValue>,
}
impl Operation {
    fn terminal_publication(&self) -> Option<()> { Some(()) }
    fn acknowledge_result_page(&mut self, token: TypedOperationResultToken) -> Result<bool, Fault> {
        if self.result_page.as_ref().is_none_or(|page| page.token != token)
            || self.stage != MountedTypedCommandFullOperationStage::AwaitingAck
        { return Ok(false); }
        self.stage = MountedTypedCommandFullOperationStage::Retiring;
        Ok(true)
    }
}
struct Registry<T>(BTreeMap<u64, T>);
impl<T> Registry<T> {
    fn new() -> Self { Self(BTreeMap::new()) }
    fn get(&self, key: u64) -> Option<&T> { self.0.get(&key) }
    fn get_mut(&mut self, key: u64) -> Option<&mut T> { self.0.get_mut(&key) }
    fn can_insert(&self, key: u64) -> bool { self.get(key).is_none() }
    fn insert_admitted(&mut self, key: u64, value: T) { assert!(self.0.insert(key, value).is_none()); }
}
struct Outbox { items: Vec<TypedOperationCompletionWitness>, capacity: usize }
impl Outbox { fn push(&mut self, witness: TypedOperationCompletionWitness) { self.items.push(witness); } }
struct Tools { live_runtime_instance_id: Option<u32>, tool_operations: Registry<Operation>, typed_completion_outbox: Outbox }
struct Media { segmented_downloads: Registry<Output>, segmented_closures: Registry<()>, reserved_terminal: Option<(u64, Option<()>)> }
struct MembersCtx { tools: Tools, media: Media }

#[test]
fn premature_ack_retains_the_original_page_for_retry() {
    let token = TypedDownloadToken { receiver: 7, operation: u64::MAX, generation: 3, sequence: 5, attempt: 1 };
    let mut members = MembersCtx {
        tools: Tools { live_runtime_instance_id: Some(token.receiver), tool_operations: Registry::new(), typed_completion_outbox: Outbox { items: Vec::new(), capacity: 1 } },
        media: Media { segmented_downloads: Registry::new(), segmented_closures: Registry::new(), reserved_terminal: Some((token.operation, None)) },
    };
    members.tools.tool_operations.insert_admitted(token.operation, Operation {
        stage: MountedTypedCommandFullOperationStage::AwaitingAck,
        result_page: Some(ResultPage { token, lane: TypedOperationResultLane::Download }),
        publication: Some(ArtifactToolCompletionValue::Download(Ok(Output { media_export_handle: None, typed_download_origin: None }), Ephemeral { transient: vec![()], ..Default::default() })),
    });
    assert!(matches!(members.acknowledge_typed_operation_result(token), Err(_)));
    assert!(members.media.segmented_downloads.get(token.operation).is_none());
    assert!(members.media.reserved_terminal.as_ref().unwrap().1.is_none());
    assert!(members.tools.typed_completion_outbox.items.is_empty());
    let operation = members.tools.tool_operations.get_mut(token.operation).unwrap();
    assert!(operation.stage == MountedTypedCommandFullOperationStage::AwaitingAck);
    let Some(ArtifactToolCompletionValue::Download(Ok(_), ephemeral)) = operation.publication.as_mut() else { panic!("missing original") };
    ephemeral.transient.clear();
    assert!(matches!(members.acknowledge_typed_operation_result(token), Ok(true)));
    assert!(members.media.reserved_terminal.as_ref().unwrap().1.is_some());
    assert_eq!(members.tools.typed_completion_outbox.items.len(), 1);
    assert_eq!(members.media.segmented_downloads.get(token.operation).unwrap().typed_download_origin, Some(token));
}
