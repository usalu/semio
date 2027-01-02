//! 🧬️ Energy results window-config schema: what one concrete `energy.results` window shows, the prices it
//! costs energy with and the runs it keeps for comparison. Source of record: `🔣️.json`.

/// 🎚️ The view of one results window. `zone` 0 is the building, `n` the n-th zone; a price of zero means
/// not priced; `kept` holds the kept runs as `name:v1,…,v12` entries separated by `;`.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::NativeReceive, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
pub struct ResultsViewState {
    pub section: String,
    pub zone: u32,
    pub trace: String,
    pub span: String,
    pub offset: u32,
    pub page: u32,
    pub currency: String,
    pub electricity_per_kwh: f64,
    pub electricity_per_kw_month: f64,
    pub electricity_per_month: f64,
    pub electricity_export_per_kwh: f64,
    pub natural_gas_per_kwh: f64,
    pub district_heating_per_kwh: f64,
    pub district_cooling_per_kwh: f64,
    pub other_fuel_per_kwh: f64,
    /// 💰️ One bit per authored price in tariff order; an entered zero stays present.
    pub price_presence: u32,
    /// 🌿️ The entered and preset factors, the text form of the ledger's factor set.
    pub factors: String,
    pub parametric_axes: String,
    pub parametric_journal: String,
    pub kept: String,
    pub kept_count: u32,
}

impl Default for ResultsViewState {
    fn default() -> Self {
        Self {
            section: "summary".to_string(),
            zone: 0,
            trace: String::new(),
            span: "run".to_string(),
            offset: 0,
            page: 0,
            currency: String::new(),
            electricity_per_kwh: 0.0,
            electricity_per_kw_month: 0.0,
            electricity_per_month: 0.0,
            electricity_export_per_kwh: 0.0,
            natural_gas_per_kwh: 0.0,
            district_heating_per_kwh: 0.0,
            district_cooling_per_kwh: 0.0,
            other_fuel_per_kwh: 0.0,
            price_presence: 0,
            factors: String::new(),
            parametric_axes: String::new(),
            parametric_journal: String::new(),
            kept: String::new(),
            kept_count: 0,
        }
    }
}

impl ResultsViewState {
    /// ✅️ Prices are finite and not negative and the kept runs stay within their bound.
    pub fn is_valid(&self) -> bool {
        [self.electricity_per_kwh, self.electricity_per_kw_month, self.electricity_per_month, self.electricity_export_per_kwh, self.natural_gas_per_kwh, self.district_heating_per_kwh, self.district_cooling_per_kwh, self.other_fuel_per_kwh].iter().all(|price| price.is_finite() && *price >= 0.0) && self.price_presence <= 255 && self.kept.len() <= KEPT_BYTES && self.parametric_axes.len() <= 512 && self.parametric_journal.len() <= 8192 && semio_s_plugin_energy_engine_results::ledger::Factors::from_text(&self.factors).is_some() && self.currency.len() <= 16
    }
}

/// 🧱️ The most bytes the kept runs may occupy.
pub const KEPT_BYTES: usize = 8_192;

/// 🎚️ Persisted local state of ONE concrete `energy.results` window.
#[derive(semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::NativeReceive, Clone, Debug, Default, PartialEq, semio_os_kernel::DslArtifact, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase", default)]
#[cfg_attr(test, serde(rename_all = "camelCase", default))]
#[dsl(layout = "lines")]
#[artifact(id = "energy.resultswindowconfig")]
pub struct EnergyResultsWindowConfig {
    #[dsl(block)]
    pub view: ResultsViewState,
}

/// 🔺️ Sparse field delta over [`EnergyResultsWindowConfig`].
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct EnergyResultsWindowConfigDiff {
    #[value(skip_serializing_if = "Option::is_none")]
    pub view: Option<ResultsViewState>,
}

impl protocol::MutationDiff<EnergyResultsWindowConfig> for EnergyResultsWindowConfigDiff {}

impl protocol::ColdMutationDiff<EnergyResultsWindowConfig> for EnergyResultsWindowConfigDiff {
    fn absorb(&mut self, other: Self) {
        if other.view.is_some() {
            self.view = other.view;
        }
    }

    fn apply(&self, base: &mut EnergyResultsWindowConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        if let Some(value) = &self.view {
            base.view = value.clone();
        }
        Ok(())
    }
}

impl protocol::DiffAlgebra<EnergyResultsWindowConfig> for EnergyResultsWindowConfigDiff {
    fn is_empty(&self) -> bool {
        self.view.is_none()
    }
}

impl protocol::ColdDiffAlgebra<EnergyResultsWindowConfig> for EnergyResultsWindowConfigDiff {
    fn inverse(&self, base: &EnergyResultsWindowConfig) -> Self {
        Self { view: self.view.as_ref().map(|_| base.view.clone()) }
    }
}

impl semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValue for ResultsViewState {
    fn default_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Self>(), depth: 1, ..Default::default() }
    }
    fn default_work_demand() -> Result<u64, ::semio_framework_value::ValueError> {
        Ok(1)
    }
    fn admit_default<'reply>(output: &mut Option<Self>, effect: &mut ::semio_framework_value::RetainedAllocationEffect<'_>, reply: ::semio_framework_value_native_owned::native_decoding::OriginalEffectReply<'reply, ::semio_framework_value::RetainedCloneStep, ::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>) -> Result<::semio_framework_value_native_owned::native_decoding::OriginalEffectReplyComplete<'reply, ::semio_framework_value::RetainedCloneStep, ::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>, ::semio_framework_value::ValueError> {
        ::semio_framework_value_native_owned::native_decoding::owned::native_admit_default(output, <Self as ::semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValue>::default_demand(), || Self::default(), effect, reply)
    }
    fn recover_default<'reply>(_: &mut Option<Self>, _: &mut ::semio_framework_value::RetainedAllocationEffect<'_>, reply: ::semio_framework_value_native_owned::native_decoding::OriginalEffectReply<'reply, ::semio_framework_value::RetainedCloneStep, ::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>) -> Result<::semio_framework_value_native_owned::native_decoding::OriginalEffectReplyComplete<'reply, ::semio_framework_value::RetainedCloneStep, ::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>, ::semio_framework_value::ValueError> {
        Ok(reply.pending())
    }
}

impl semio_framework_value_native_owned::native_decoding::owned::NativeDefault for ResultsViewState {
    type Cursor = semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValueCursor<Self>;
    fn default_cursor() -> Self::Cursor {
        semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValueCursor::new()
    }
}
