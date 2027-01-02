//! 📂️ Routes one picked file to the dialect whose owner editor opens it: format resolution, revision pick by head sniff and the package content check, every dead end a named refusal. Rust twin of the TypeScript `routePickedFileV1`, the one entry the native shell's Open file calls.

use super::*;

/// 🔬️ One immutable product-supplied bounded native file probe.
pub struct NativePickedFileProbe {
    extension: &'static str,
    head_bytes: usize,
    identify: fn(&[u8]) -> Option<&'static str>,
    zip: Option<NativeSingleFileTransport>,
}

/// 📦️ A product-declared ZIP alias for a natural document codec.
#[derive(Clone, Copy)]
pub struct NativeSingleFileTransport { pub member_suffix: &'static str, pub maximum_bytes: usize }

fn native_file_extension_valid(extension: &str) -> bool {
    extension.starts_with('.') && extension.len() > 1 && extension[1..].bytes().all(|byte| byte.is_ascii_alphanumeric())
}

impl NativePickedFileProbe {
    /// 🌱️ Declares one extension and its maximum inspected prefix.
    pub const fn new(extension: &'static str, head_bytes: usize, identify: fn(&[u8]) -> Option<&'static str>) -> Self {
        Self { extension, head_bytes, identify, zip: None }
    }

    /// 📦️ Declares that edition inspection runs on the one verified inner file.
    pub const fn single_file_zip(extension: &'static str, member_suffix: &'static str, maximum_bytes: usize, head_bytes: usize, identify: fn(&[u8]) -> Option<&'static str>) -> Self {
        Self { extension, head_bytes, identify, zip: Some(NativeSingleFileTransport { member_suffix, maximum_bytes }) }
    }

    /// 🔗️ The original natural suffix and output bound for a ZIP transport.
    pub fn zip_transport(&self) -> Option<NativeSingleFileTransport> { self.zip }

    /// 📏️ The maximum prefix this probe accepts.
    pub fn head_bytes(&self) -> usize { self.head_bytes }
    /// 🧭️ Returns an exact artifact coordinate only when the prefix proves it.
    pub fn identify(&self, head: &[u8]) -> Option<&'static str> {
        (head.len() <= self.head_bytes).then(|| (self.identify)(head)).flatten()
    }
}

/// 🚫️ Refusal to install an invalid or previously installed probe inventory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativePickedFileProbeRegistryError { Invalid, Duplicate, AlreadyInstalled }

static NATIVE_PICKED_FILE_PROBES: std::sync::OnceLock<&'static [NativePickedFileProbe]> = std::sync::OnceLock::new();

/// 🗂️ Installs the product inventory once, before the native shell starts.
pub fn install_native_picked_file_probes(probes: &'static [NativePickedFileProbe]) -> Result<(), NativePickedFileProbeRegistryError> {
    for (index, probe) in probes.iter().enumerate() {
        if probe.head_bytes == 0 || !native_file_extension_valid(probe.extension)
            || probe.zip.is_some_and(|zip| zip.maximum_bytes == 0 || !native_file_extension_valid(zip.member_suffix)
                || !probes.iter().any(|entry| entry.zip.is_none() && entry.extension.eq_ignore_ascii_case(zip.member_suffix))) {
            return Err(NativePickedFileProbeRegistryError::Invalid);
        }
        if probes[..index].iter().any(|other| other.extension.eq_ignore_ascii_case(probe.extension)) {
            return Err(NativePickedFileProbeRegistryError::Duplicate);
        }
    }
    NATIVE_PICKED_FILE_PROBES.set(probes).map_err(|_| NativePickedFileProbeRegistryError::AlreadyInstalled)
}

/// 🔎️ Finds the unique probe for a picked filename's exact extension.
pub fn registered_native_picked_file_probe(name: &str) -> Option<&'static NativePickedFileProbe> {
    let file = name.rsplit(['/', '\\']).next()?;
    let (_, extension) = file.rsplit_once('.')?;
    NATIVE_PICKED_FILE_PROBES.get()?.iter().find(|probe| probe.extension[1..].eq_ignore_ascii_case(extension))
}

/// 📂️ Additional picker suffixes whose contained natural format the mounted codec already admits.
pub fn native_single_file_zip_extensions(extensions: &[String]) -> impl Iterator<Item = &'static str> + '_ {
    NATIVE_PICKED_FILE_PROBES.get().into_iter().flat_map(|probes| probes.iter()).filter_map(move |probe| {
        let zip = probe.zip?;
        extensions.iter().any(|extension| extension.eq_ignore_ascii_case(&zip.member_suffix[1..])).then_some(&probe.extension[1..])
    })
}

#[cfg(test)]
mod native_probe_tests {
    use super::*;

    fn identify(bytes: &[u8]) -> Option<&'static str> { (bytes == b"ok").then_some("test@1/*") }
    static PROBES: [NativePickedFileProbe; 2] = [
        NativePickedFileProbe::new(".ifc", 2, identify),
        NativePickedFileProbe::single_file_zip(".ifczip", ".ifc", 256 * 1024 * 1024, 2, identify),
    ];

    #[test]
    fn native_probe_registration_is_immutable_and_extension_exact() {
        install_native_picked_file_probes(&PROBES).unwrap();
        assert_eq!(install_native_picked_file_probes(&PROBES), Err(NativePickedFileProbeRegistryError::AlreadyInstalled));
        let probe = registered_native_picked_file_probe("/work/MODEL.IFC").unwrap();
        assert_eq!(probe.head_bytes(), 2);
        assert_eq!(probe.identify(b"ok"), Some("test@1/*"));
        assert_eq!(probe.identify(b"ok!"), None);
        assert!(registered_native_picked_file_probe("model.ifc.txt").is_none());
        let zip = registered_native_picked_file_probe("model.IFCZIP").unwrap();
        assert_eq!(zip.zip_transport().unwrap().member_suffix, ".ifc");
        assert_eq!(native_single_file_zip_extensions(&["IFC".into()]).collect::<Vec<_>>(), vec!["ifczip"]);
        assert_eq!(native_single_file_zip_extensions(&["step".into()]).count(), 0);
    }
}

/// 🪝️ What routing needs from its composition root: the registered format claims, the dialect coordinate whose owner opens each format, and the optional revision and package claims.
pub trait PickedFileCatalog {
    fn descriptors(&self) -> Vec<FormatDescriptor>;
    fn artifact_ref_of(&self, kind_id: &str) -> Option<String>;
    /// 🔬️ Supplies a settled content probe for this pick, or the absence of a probe.
    fn content_revision(&self, _kind_id: &str) -> Option<Option<String>> { None }
    fn revisions_of(&self, _kind_id: &str) -> Vec<RevisionSniff> {
        Vec::new()
    }
    fn package_of(&self, _kind_id: &str) -> Option<PackageClaim> {
        None
    }
}

/// 🔬️ How many leading bytes of a picked file the revision sniff may read.
pub const PICKED_FILE_SNIFF_BYTES: usize = 4096;

/// 🚫️ Every way an Open file refuses a picked file before any document is created; the kebab names are the shared refusal vocabulary's keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickedFileRefusal {
    FormatUnresolved,
    FormatAmbiguous,
    FormatCatalogUnavailable,
    OwnerUnavailable,
    ContentMismatch,
}

impl PickedFileRefusal {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::FormatUnresolved => "format-unresolved",
            Self::FormatAmbiguous => "format-ambiguous",
            Self::FormatCatalogUnavailable => "format-catalog-unavailable",
            Self::OwnerUnavailable => "owner-unavailable",
            Self::ContentMismatch => "content-mismatch",
        }
    }
}

/// 🧭️ A routed file with the resolution that decided it, or the refusal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PickedFileRoute {
    Routed { artifact_ref: String, resolution: FormatResolution },
    Refused(PickedFileRefusal),
}

/// 📂️ Routes `file_name` (and its optional MIME claim); `content` is the package source of the picked bytes, absent when the host supplies none. Cancellation stops the check instead of refusing.
pub fn route_picked_file(catalog: Option<&dyn PickedFileCatalog>, file_name: &str, mime: Option<&str>, read_head: &dyn Fn(usize) -> Vec<u8>, content: Option<&dyn PackageSource>) -> Result<PickedFileRoute, PackageSniffCancelled> {
    let Some(catalog) = catalog else { return Ok(PickedFileRoute::Refused(PickedFileRefusal::FormatCatalogUnavailable)) };
    let query = FormatQuery { explicit: None, file_name: Some(file_name), mime: mime.filter(|mime| !mime.is_empty()) };
    let resolution = match resolve_format_in(&catalog.descriptors(), &query) {
        Ok(Some(resolution)) => resolution,
        Ok(None) | Err(FormatResolutionError::UnknownExplicit { .. } | FormatResolutionError::Unavailable(_)) => return Ok(PickedFileRoute::Refused(PickedFileRefusal::FormatUnresolved)),
        Err(FormatResolutionError::Ambiguous { .. }) => return Ok(PickedFileRoute::Refused(PickedFileRefusal::FormatAmbiguous)),
    };
    let owner = resolution.descriptor.kind_id.as_str();
    let kind_id = match catalog.content_revision(owner) {
        Some(Some(kind)) => kind,
        Some(None) => return Ok(PickedFileRoute::Refused(PickedFileRefusal::ContentMismatch)),
        None => {
            let revisions = catalog.revisions_of(owner);
            if revisions.is_empty() { owner.to_string() } else { pick_revision(owner, &revisions, &read_head(PICKED_FILE_SNIFF_BYTES)).to_string() }
        }
    };
    let verdict = match (catalog.package_of(&kind_id), content) {
        (Some(claim), Some(source)) => Some(inspect_package(source, &claim)?),
        _ => None,
    };
    if verdict == Some(PackageVerdict::Mismatch) {
        return Ok(PickedFileRoute::Refused(PickedFileRefusal::ContentMismatch));
    }
    let artifact_ref = match verdict {
        Some(PackageVerdict::Match { artifact_ref: Some(artifact_ref) }) => Some(artifact_ref),
        _ => catalog.artifact_ref_of(&kind_id),
    };
    Ok(artifact_ref.map_or(PickedFileRoute::Refused(PickedFileRefusal::OwnerUnavailable), |artifact_ref| PickedFileRoute::Routed { artifact_ref, resolution }))
}
