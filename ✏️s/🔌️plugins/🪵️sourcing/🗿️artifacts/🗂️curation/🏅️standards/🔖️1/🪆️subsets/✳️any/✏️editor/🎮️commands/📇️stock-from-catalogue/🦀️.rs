//! 📄️ 📄️ Sourcing curation app commands command — `stock-from-catalogue`.

use crate::standards::v1::subsets::any::schema::mutations::SourcingMutation;
use crate::schema::{ModuleCatalogue, available_modules};
use crate::{CurationSnapshot, ObjectKind};
use crate::editor::sourcing::config::{SourcingCurationConfig, SourcingCurationConfigMutation};
use crate::editor::sourcing::editor_vocabulary::reset_document_effect;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use std::collections::HashSet;
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "stock-from-catalogue")]
pub struct StockFromCatalogue {}

/// 🧺️ One restock as a resumable run: it reads the installed modules once, then merges ONE module per [`StockRun::advance`], so
/// the host can report `done`/`total`, checkpoint and honour a cancel between modules. The run only reads the document; nothing is
/// published before [`StockRun::finish`], so a cancelled run leaves the document untouched (event-sourced: no partial mutation).
pub struct StockRun {
    pending: std::vec::IntoIter<ModuleCatalogue>,
    existing: HashSet<String>,
    stock: Vec<ObjectKind>,
    total: usize,
    done: usize,
}

impl StockRun {
    /// 📖️ Reads the stock already in `snapshot` and the modules the contributions lane installs.
    pub fn begin(snapshot: &CurationSnapshot, contributions_json: &str) -> Self {
        let stock = crate::stock_of(snapshot);
        let existing = stock.iter().map(|kind| kind.id.clone()).collect();
        let modules = available_modules(crate::standards::v1::subsets::any::io::text::snapshot::sourcing_modules(contributions_json));
        Self { total: modules.len(), pending: modules.into_iter(), existing, stock, done: 0 }
    }

    pub fn total(&self) -> usize {
        self.total
    }

    pub fn done(&self) -> usize {
        self.done
    }

    pub fn is_exhausted(&self) -> bool {
        self.done == self.total
    }

    /// ➕️ Merges every not-yet-present kind of the next module; `false` once every module is merged.
    pub fn advance(&mut self) -> bool {
        let Some(module) = self.pending.next() else { return false };
        self.stock.extend(module.kinds.into_iter().filter(|kind| self.existing.insert(kind.id.clone())));
        self.done += 1;
        true
    }

    /// 🏁️ The restocked document: the merged stock over the untouched `curated` selection.
    pub fn finish(self, snapshot: &CurationSnapshot) -> CurationSnapshot {
        crate::curation_snapshot_from_stock(&self.stock, snapshot.curated.clone())
    }
}

/// 🧺️ `stock` is a bulk-populated reference catalogue, never hand-authored item-by-item — this
/// merges in every not-yet-present catalogue kind, leaving `curated` untouched, and (like every
/// other whole-document-replace command in this file) goes through `reset_document_effect`
/// rather than a targeted mutation: there is no `create-object-kind` mutation to emit one-by-one.
/// The UI runs the same [`StockRun`] step by step as the resumable `StockFromCatalogueWork`; this runs it to the end.
pub fn handle(_payload: &StockFromCatalogue, doc: &ArtifactView<'_, CurationSnapshot>, cfg: &ConfigView<'_, SourcingCurationConfig>) -> Result<Emit<SourcingMutation, SourcingCurationConfigMutation>, Fault> {
    let mut run = StockRun::begin(doc.snapshot, &cfg.snapshot.contributions_json);
    while run.advance() {}
    Ok(Emit { effects: vec![reset_document_effect(&run.finish(doc.snapshot))], ..Default::default() })
}
