//! 🏗️ The snapshot builder and the subset example tables. See [`super`].

use super::*;
use std::collections::BTreeMap;

/// ❄️ Owns wire DTOs for explicitly selected reference decisions and synchronous diff application.
pub struct SnapshotBuilder<S, M> {
    pub(super) snapshot: S,
    _mutation: std::marker::PhantomData<fn() -> M>,
}

impl<S, M> SnapshotBuilder<S, M> {
    fn wrap(snapshot: S) -> Self {
        Self { snapshot, _mutation: std::marker::PhantomData }
    }
}

impl<S, M> ArtifactBuilder for SnapshotBuilder<S, M>
where
    S: Default + Clone + PartialEq + pack::snapshot::ArtifactDsl + ArtifactPack,
    M: protocol::ColdMutation<S>,
{
    type Snapshot = S;
    type Mutation = M;
    type Diff = <M as ::protocol::ColdMutation<S>>::ReferenceDiff;

    fn empty() -> Self {
        Self::wrap(S::default())
    }
    fn from_snapshot(snapshot: S) -> Self {
        Self::wrap(snapshot)
    }
    fn from_text(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        Ok(Self::wrap(S::parse_dsl(text)?))
    }
    fn from_binary(bytes: &[u8]) -> Result<Self, store::PackError> {
        Ok(Self::wrap(S::decode_pack(bytes)?))
    }
    fn mutate(self, mutation: M) -> (Self, protocol::MutationOutcome<<M as ::protocol::ColdMutation<S>>::ReferenceDiff>) {
        let (snapshot, outcome) = store::os_store::replay::apply_outcome(&self.snapshot, mutation.diff(&self.snapshot));
        drop(mutation);
        drop(self.snapshot);
        (Self::wrap(snapshot), outcome)
    }
    fn absorb(self, diff: <M as ::protocol::ColdMutation<S>>::ReferenceDiff) -> protocol::MutationApplyResult<Self> {
        let applied = protocol::apply_diff_cold(&diff, &self.snapshot);
        drop(diff);
        drop(self.snapshot);
        applied.map(Self::wrap)
    }
    fn build(self) -> Result<S, Vec<semio_framework_diagnostic::Diagnostic>> {
        Ok(self.snapshot)
    }
}

type SubsetExampleKey = (&'static str, &'static str, &'static str);
type SubsetExamples = BTreeMap<SubsetExampleKey, Vec<ExampleSource>>;

fn subset_example_key(dialect: &Dialect) -> SubsetExampleKey {
    (dialect.artifact_kind, dialect.standard.0, dialect.subset.0)
}

fn subset_example_table() -> &'static std::sync::Mutex<SubsetExamples> {
    static TABLE: std::sync::OnceLock<std::sync::Mutex<SubsetExamples>> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| std::sync::Mutex::new(BTreeMap::new()))
}

pub fn remember_subset_examples(dialect: Dialect, examples: &[ExampleSource]) {
    if examples.is_empty() {
        return;
    }
    subset_example_table().lock().expect("subset example catalogue").insert(subset_example_key(&dialect), examples.to_vec());
}

/// 📚️ Examples a subset declaration registered for `dialect`.
pub(super) fn subset_examples(dialect: &Dialect) -> Vec<ExampleSource> {
    subset_example_table().lock().expect("subset example catalogue").get(&subset_example_key(dialect)).cloned().unwrap_or_default()
}

/// 📚️ Resolves one named subset document without changing its artifact.
pub(super) fn catalogue_example_by_id(examples: Vec<ExampleSource>, example_id: &str) -> Result<String, Fault> {
    match examples.into_iter().find(|source| source.id() == example_id) {
        Some(source) => Ok(source.document()),
        None => Err(Fault::new(FaultOrigin::App, FaultCode::new("app.example.unknown"), format!("no registered example '{example_id}'"))),
    }
}
