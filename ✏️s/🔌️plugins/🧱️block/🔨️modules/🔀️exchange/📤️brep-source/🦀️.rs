//! 📤️ Exact original BRep export shared by Block editors.
use semio_plugin::Fault;
use semio_s_plugin_block::BlockRepresentation;
#[path = "🧭️target/🦀️.rs"]
mod target;
use target::{Resolution, Scan, Source};
pub use target::Target;
#[path = "📖️retained.rs"]
mod retained;
#[path = "retained-plan.rs"]
mod retained_plan;
use retained::{FoundSource, RetainedRead};

use semio_framework::kernel::Effect;
use crate::{DERIVED_GLB_DATA_URL_PREFIX, FileBase64, Language, PART_URL_BYTES, Publication, file_stem, language, publication};
use semio_s_plugin_block_hubs::brep::{SOURCE_CARRIER_HEADER_BYTES, SourceCarrierHeader, SourceCarrierLocator, parse_source_carrier, parse_source_header, source_carrier_range};

#[derive(Default)]
pub struct BrepExport { scan: Scan, probe: Option<SourceProbe>, reader: RetainedRead, plan: retained_plan::RetainedPlan, found: Option<FoundSource>, selected: Option<usize> }

impl BrepExport {
    /// 📐️ Quotes any retained source request or reply still requiring paid closure.
    pub fn close_demand(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { if !self.reader.idle() { self.reader.demand(body) } else { self.plan.close_demand(body) } }
    /// ♻️ Returns a pending retained request under its original operation.
    pub fn close(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> { if !self.reader.idle() { self.reader.close(cx)?; return Ok(false); } self.plan.close(cx) }
    /// 🧹️ Whether no host range request or reply remains held.
    pub fn terminal_is_empty(&self) -> bool { self.reader.idle() && self.plan.empty() }

    /// 📏️ Quotes the next settled retained-plan construction.
    pub fn work_demand(&self, records: &[BlockRepresentation], revision: [u8;32], transport: bool, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        let base=std::mem::size_of::<Self>();
        let mut demand=semio_framework_value::RetirementDemand { depth: 1, ..Default::default() };
        if transport {
            let index=self.selected.unwrap_or(self.scan.index);
            if let Some(url)=records.get(index).and_then(|row|row.mesh_url.as_deref()).filter(|url|url.starts_with("semio-blob:")) {
                if let Some(found)=self.found.as_ref().filter(|found| self.selected==Some(found.index) && found.index==index) {
                    demand=self.plan.work_demand(url,&found.range,&revision,found.name())?;
                } else if semio_framework_replication_mutation::parse_byte_file_url(url).is_some() {
                    demand=self.reader.work_demand(self.probe.as_ref(),url,body)?;
                }
            }
        }
        demand.copy_bytes=demand.copy_bytes.checked_add(base).ok_or_else(||semio_framework_value::ValueError::invariant("retained export demand overflow"))?;
        Ok(demand)
    }

    /// 📖️ Resolves inline and retained candidates under the exact mounted operation.
    pub fn step_mounted(
        &mut self, records: &[BlockRepresentation], target: Target<'_>, locale: &str,
        operation: u64, generation: u64, revision: [u8; 32], instance: u32,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<Option<Publication>, semio_framework_job::OriginalTurnFailure> {
        let resolution = if let Some(index) = self.selected {
            Resolution::Export(index)
        } else {
            let row = records.get(self.scan.index);
            let index = self.scan.index; let mut failure = None;
            let resolution = self.scan.step(target, row.map(|row| row.id.as_str()), || {
                let url = row.and_then(|row| row.mesh_url.as_deref());
                if let Some(url) = url.filter(|url| url.starts_with("semio-blob:")) {
                    match self.reader.step(&mut self.probe, url, index, operation, generation, revision, instance, cx) {
                        Ok((source, found)) => { if let Some(found) = found { self.found = Some(found); } source }
                        Err(error) => { failure = Some(error); Source::Pending }
                    }
                } else { inline_probe(&mut self.probe, url) }
            });
            if let Some(error) = failure { return Err(error); }
            resolution
        };
        let index = match resolution {
            Resolution::Pending => return Ok(None),
            Resolution::Export(index) => index,
            reason => return Ok(Some(refusal(reason, target, locale))),
        };
        let url = records[index].mesh_url.as_deref();
        if let Some(url) = url.filter(|url| url.starts_with("semio-blob:")) {
            if !self.found.as_ref().is_some_and(|found| found.index == index) {
                self.selected = Some(index);
                let (source, found) = self.reader.step(&mut self.probe, url, index, operation, generation, revision, instance, cx)?;
                match source {
                    Source::Pending => return Ok(None),
                    Source::Absent => return Ok(Some(refusal(Resolution::NoSource, target, locale))),
                    Source::Damaged => return Ok(Some(refusal(Resolution::Damaged, target, locale))),
                    Source::Available => self.found = found,
                }
            }
            self.selected = Some(index);
            let found = self.found.as_ref().filter(|found| found.index == index).ok_or_else(|| semio_framework_value::ValueError::invariant("retained source claim missing"))?;
            return Ok(self.plan.step(url, found.range.clone(), revision, found.name(), cx)?.map(Publication::Inline));
        }
        Ok(Some(match with_source(url, |bytes, id| publication(format!("{}.sbrep", file_stem(id)), "sbrep", bytes, None)) {
            Ok(Some(result)) => result?,
            Ok(None) => refusal(Resolution::NoSource, target, locale),
            Err(()) => refusal(Resolution::Damaged, target, locale),
        }))
    }

    /// 📥️ Examines one representation per funded turn and returns only a resolved original.
    pub fn step(
        &mut self, records: &[BlockRepresentation], target: Target<'_>, locale: &str,
    ) -> Result<Option<Publication>, Fault> {
        let row = records.get(self.scan.index);
        let resolution = self.scan.step(target, row.map(|row| row.id.as_str()), || {
            inline_probe(&mut self.probe, row.and_then(|row| row.mesh_url.as_deref()))
        });
        let result = match resolution {
            Resolution::Pending => return Ok(None),
            Resolution::Export(index) => {
                let mesh_url = records[index].mesh_url.as_deref();
                return match with_source(mesh_url, |bytes, id| publication(format!("{}.sbrep", file_stem(id)), "sbrep", bytes, None)) {
                    Ok(Some(result)) => result.map(Some),
                    Ok(None) => Ok(Some(refusal(Resolution::NoSource, target, locale))),
                    Err(()) => Ok(Some(refusal(Resolution::Damaged, target, locale))),
                };
            }
            refusal_reason => refusal(refusal_reason, target, locale),
        };
        Ok(Some(result))
    }
}

#[cfg(test)]
fn retained_publication(url: &str, range: std::ops::Range<usize>, revision: [u8; 32], name: &str) -> Publication {
    let revision = semio_framework_replication_mutation::address_text(&revision);
    let plan = format!(r#"{{"version":1,"revision":"{}","url":"{}","offset":"{}","length":"{}"}}"#, revision, url, range.start, range.len());
    Publication::Inline(vec![Effect::DownloadMediaExport { filename: format!("{}.sbrep", file_stem(name)), mime_type: "application/octet-stream".into(), data: plan, encoding: Some("retained-byte-range-v1".into()) }])
}

fn source_range(url: Option<&str>) -> Result<Option<(FileBase64<'_>, std::ops::Range<usize>)>, ()> {
    let Some(url) = url.filter(|url| url.starts_with(DERIVED_GLB_DATA_URL_PREFIX) && url.len() <= PART_URL_BYTES) else {
        return Ok(None);
    };
    let file = FileBase64::from_payload(url).map_err(|_| ())?.ok_or(())?;
    let length = file.decoded_len().map_err(|_| ())?;
    let range = source_carrier_range(length, |range| {
        file.read_range(range).map_err(|_| semio_s_plugin_block_hubs::brep::Refusal::Encoding)
    }).map_err(|_| ())?;
    Ok(range.map(|range| (file, range)))
}

enum SourceProbe {
    Locate(SourceCarrierLocator),
    Header(std::ops::Range<usize>),
    Claim(std::ops::Range<usize>, SourceCarrierHeader),
}

impl SourceProbe {
    fn next_range(&self) -> Result<std::ops::Range<usize>, ()> {
        match self {
            Self::Locate(locator) => locator.next_range().map_err(|_| ())?.ok_or(()),
            Self::Header(range) => Ok(range.start..range.start + SOURCE_CARRIER_HEADER_BYTES),
            Self::Claim(range, header) => Ok(range.start..range.start + header.pack_offset()),
        }
    }

    fn accept(self, bytes: &[u8]) -> Result<Result<Self, Source>, ()> {
        if bytes.len() != self.next_range()?.len() { return Err(()); }
        match self {
            Self::Locate(mut locator) => match locator.accept(bytes).map_err(|_| ())? {
                None => Ok(Ok(Self::Locate(locator))),
                Some(None) => Ok(Err(Source::Absent)),
                Some(Some(range)) if range.len() >= SOURCE_CARRIER_HEADER_BYTES => Ok(Ok(Self::Header(range))),
                Some(Some(_)) => Err(()),
            },
            Self::Header(range) => {
                let header = parse_source_header(bytes, range.len()).map_err(|_| ())?;
                Ok(Ok(Self::Claim(range, header)))
            }
            Self::Claim(_, header) => { header.claim(bytes).map_err(|_| ())?; Ok(Err(Source::Available)) }
        }
    }
}

fn inline_probe(probe: &mut Option<SourceProbe>, url: Option<&str>) -> Source {
    let result = (|| {
        let Some(url) = url.filter(|url| url.starts_with(DERIVED_GLB_DATA_URL_PREFIX) && url.len() <= PART_URL_BYTES) else { return Ok(Err(Source::Absent)); };
        let file = FileBase64::from_payload(url).map_err(|_| ())?.ok_or(())?;
        if probe.is_none() {
            let length = file.decoded_len().map_err(|_| ())?;
            *probe = Some(SourceProbe::Locate(SourceCarrierLocator::new(length).map_err(|_| ())?));
        }
        let range = probe.as_ref().ok_or(())?.next_range()?;
        let bytes = file.read_range(range).map_err(|_| ())?;
        probe.take().ok_or(())?.accept(&bytes)
    })();
    match result {
        Ok(Ok(next)) => { *probe = Some(next); Source::Pending }
        Ok(Err(source)) => { *probe = None; source }
        Err(()) => { *probe = None; Source::Damaged }
    }
}

fn with_source<T>(mesh_url: Option<&str>, visit: impl FnOnce(&[u8], &str) -> T) -> Result<Option<T>, ()> {
    let Some((file, range)) = source_range(mesh_url)? else { return Ok(None); };
    let carrier = file.read_range(range).map_err(|_| ())?;
    let source = parse_source_carrier(&carrier).map_err(|_| ())?;
    Ok(Some(visit(&carrier, source.claimed_source_id)))
}

fn refusal(reason: Resolution, target: Target<'_>, locale: &str) -> Publication {
    let selected = matches!(target, Target::Exact(_));
    let (code, en, de) = match reason {
        Resolution::Choose => (
            "block.brep.choose-representation",
            "Select one representation with an original Semio BRep source to export.",
            "Wähle zum Export eine Darstellung mit einer ursprünglichen Semio-BRep-Quelle.",
        ),
        Resolution::Damaged => (
            "block.brep.invalid-source",
            "The embedded Semio BRep source is invalid.",
            "Die eingebettete Semio-BRep-Quelle ist beschädigt.",
        ),
        Resolution::MissingTarget => (
            "block.brep.representation-missing",
            "The selected representation is missing. Select a representation to export.",
            "Die gewählte Darstellung fehlt. Wähle eine Darstellung zum Export aus.",
        ),
        _ if selected => (
            "block.brep.representation-source-missing",
            "The selected representation has no original Semio BRep source.",
            "Die gewählte Darstellung enthält keine ursprüngliche Semio-BRep-Quelle.",
        ),
        _ => (
            "block.brep.source-missing",
            "This block contains no original Semio BRep source.",
            "Dieser Block enthält keine ursprüngliche Semio-BRep-Quelle.",
        ),
    };
    Publication::Refused(match language(locale) { Some(Language::De) => de, Some(Language::En) => en, None => code }.into())
}

/// 📦️ Resolves an original for the direct typed command and the inline file API.
pub fn export(
    records: &[BlockRepresentation], target: Target<'_>, locale: &str,
) -> Result<Publication, Fault> {
    let mut scan = BrepExport::default();
    loop {
        if let Some(publication) = scan.step(records, target, locale)? { return Ok(publication); }
    }
}


#[cfg(test)]
#[path = "🧪️probe.rs"]
mod probe_tests;

#[cfg(test)]
#[path = "🧪️shared.rs"]
mod shared_tests;
