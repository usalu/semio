//! 📋 Resolves the manifest's exact checked file export for the mounted app.
use semio_framework::{
    ActionArgDef, AppDefinition, ArgSchema, DslValue, MediaType,
    NATURAL_FILE_PORT_ID, OPEN_ARTIFACT_FILE_ACTION_ID, SAVE_ARTIFACT_FILE_ACTION_ID,
    manifest::{EXPORT_MEDIA_FILE_ACTION_ID, EXPORT_PLAYBACK_FILE_ACTION_ID, EXPORT_SNAPSHOT_FILE_ACTION_ID, KEEP_PLAYBACK_ARTIFACT_ACTION_ID, MediaPortDirection, is_media_file_export_action, media_file_export_port},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeMediaDeclaration {
    pub(super) port: String,
    pub(super) format_kind: String,
    pub(super) mime: String,
    pub(super) media_type: MediaType,
    filename: String,
    pub(super) reference: bool,
    pub(super) reference_only: bool,
    extensions: Vec<String>,
    variants: NativeMediaVariants,
}

impl NativeMediaDeclaration {
    /// 🔎 Resolves a native Save from a mounted application's static declaration.
    pub fn for_app(app: &AppDefinition, action_id: &str) -> Option<Self> {
        let natural = action_id == SAVE_ARTIFACT_FILE_ACTION_ID;
        let checked_id = if natural { EXPORT_MEDIA_FILE_ACTION_ID } else { action_id };
        let Some(([port, filename, mime, kind], media_type, variants)) = declared_fields(app, checked_id, !natural) else {
            if !natural || app.commands.iter().any(|command| command.id == EXPORT_MEDIA_FILE_ACTION_ID) { return None; }
            return natural_reference_declaration(app);
        };
        let reference = port == NATURAL_FILE_PORT_ID && filename.rsplit_once('.').is_some_and(|(_, suffix)| {
            natural_reference(app, kind, mime, false, Some(suffix))
        });
        if natural && !reference { return None; }
        let extensions = if natural { natural_open_extensions(app, filename.rsplit_once('.')?.1) } else { Vec::new() };
        Some(Self { port: port.into(), format_kind: kind.into(), mime: mime.into(), media_type, filename: filename.into(), reference, reference_only: false, extensions, variants })
    }

    /// 📥️ Resolves an exact ordinary binary natural import for generated media.
    pub fn for_generated_import(app: &AppDefinition, format_kind: &str, mime: &str) -> Option<Self> {
        let declaration = Self::for_app(app, SAVE_ARTIFACT_FILE_ACTION_ID)?;
        generated_import_matches(&declaration, format_kind, mime,
            app.io.import_formats.iter().any(|kind| kind == format_kind)
                && natural_reference(app, format_kind, mime, true, declaration.extension())).then_some(declaration)
    }

    /// 🎚️ Applies a format variant from the manifest's static choices.
    pub fn select_variant(&mut self, args: Option<&DslValue>) -> bool { self.variants.select(args) }

    pub(super) fn variant(&self) -> u32 { self.variants.selected }

    /// 🎧️ Captures playback scope from the owned window action and this declared output.
    pub fn playback_selection(&self, instance: u32, args: &DslValue) -> Option<super::super::native_handle_doors::ProgramMediaPlaybackResource> {
        if self.port != semio_plugin::app::MEDIA_PLAYBACK_OUTPUT_PORT { return None; }
        let document = args.get("parentDocumentId")?.as_str()?;
        if document.is_empty() || document.chars().take(513).count() > 512 { return None; }
        let number = |name| {
            let text = args.get(name)?.as_str()?;
            text.parse::<u64>().ok().filter(|value| value.to_string() == text)
        };
        let window_config_generation = match args.get("windowConfigGeneration") {
            None => None,
            Some(_) => Some(number("windowConfigGeneration")?),
        };
        let window_id = if window_config_generation.is_some() { Some(args.get("windowId")?.as_str()?.to_owned()) } else { None };
        let variant = args.get("variant")?.as_f64()?;
        if !(0.0..=f64::from(u32::MAX)).contains(&variant) || variant.fract() != 0.0 { return None; }
        Some(super::super::native_handle_doors::ProgramMediaPlaybackResource {
            instance, port: self.port.clone(), parent_document_id: document.into(), revision: number("revision")?,
            generation: number("generation").filter(|generation| *generation != 0)?, variant: variant as u32, media_type: self.mime.clone(),
            window_id, window_config_generation,
        })
    }

    /// 🎟️ Selects the mounted ordinary PDF binary source declaration.
    pub fn natural_pdf_source(&self) -> Option<semio_framework::kernel::NaturalSourceWireDeclaration> {
        (self.reference && self.format_kind == "s.stdio.pdf@1.7"
            && self.mime == "application/pdf" && self.extension() == Some("pdf"))
            .then(|| semio_framework::kernel::NaturalSourceWireDeclaration {
                format_kind: self.format_kind.clone(), media_type: self.mime.clone(),
                extension: ".pdf".to_owned(), binary: true,
            })
    }

    pub fn filename(&self) -> &str { &self.filename }
    pub fn format_kind(&self) -> &str { &self.format_kind }
    pub fn mime(&self) -> &str { &self.mime }

    /// 📂 The natural file extensions admitted by Open.
    pub fn open_extensions(&self) -> &[String] { &self.extensions }

    /// 🔎 Checks the selected path against the same suffixes as the native picker.
    pub fn accepts_open_path(&self, path: &std::path::Path) -> bool {
        path.extension().and_then(|value| value.to_str())
            .is_some_and(|suffix| self.extensions.iter().any(|extension| suffix.eq_ignore_ascii_case(extension)))
    }

    /// 📂 Uses the manifest-owned extension in the native Save picker.
    pub fn extension(&self) -> Option<&str> {
        self.filename.rsplit_once('.').map(|(_, extension)| extension)
            .filter(|value| !value.is_empty())
    }
}

fn generated_import_matches(declaration: &NativeMediaDeclaration, format_kind: &str, mime: &str, binary_open: bool) -> bool {
    binary_open && declaration.reference && declaration.port == NATURAL_FILE_PORT_ID
        && !declaration.open_extensions().is_empty()
        && declaration.format_kind == format_kind && declaration.mime == mime
}

fn portable_name(name: &str) -> bool {
    if name.is_empty() || name.encode_utf16().take(129).count() > 128 || name.ends_with(['.', ' '])
        || name.chars().any(|c| c <= '\u{1f}' || c == '\u{7f}' || "/\\:*?\"<>|".contains(c))
    { return false; }
    let stem = name.split('.').next().unwrap_or_default().to_ascii_lowercase();
    !matches!(stem.as_str(), "con" | "prn" | "aux" | "nul")
        && !stem.strip_prefix("com").or_else(|| stem.strip_prefix("lpt"))
            .is_some_and(|digit| digit.len() == 1 && matches!(digit.as_bytes()[0], b'1'..=b'9'))
}

fn mime_valid(mime: &str) -> bool {
    let token = |part: &str| {
        !part.is_empty() && part.bytes().all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'!' | b'#' | b'$' | b'&' | b'^' | b'_' | b'.' | b'+' | b'-'))
    };
    mime.split_once('/').is_some_and(|(class, form)| token(class) && token(form))
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct NativeMediaVariants {
    selected: u32,
    options: Vec<u32>,
}

impl NativeMediaVariants {
    fn select(&mut self, args: Option<&DslValue>) -> bool {
        let Some(value) = args.and_then(|args| args.get("variant")) else { return true; };
        let Some(variant) = value.as_str().and_then(variant_number).filter(|variant| self.options.contains(variant))
            else { return false; };
        self.selected = variant;
        true
    }
}

fn variant_number(value: &str) -> Option<u32> {
    match value.as_bytes() {
        [b'0'] => Some(0),
        [b'1'..=b'9', ..] if value.len() <= 10 && value.bytes().all(|byte| byte.is_ascii_digit()) => value.parse().ok(),
        _ => None,
    }
}

fn declared_variants(args: &[ActionArgDef]) -> Option<NativeMediaVariants> {
    let mut declarations = args.iter().filter(|arg| arg.id == "variant");
    let Some(declaration) = declarations.next() else { return Some(NativeMediaVariants::default()); };
    let ArgSchema::String { options, option_source: None, .. } = &declaration.schema else { return None; };
    if declarations.next().is_some() { return None; }
    let selected = variant_number(declaration.default.as_ref()?.as_str()?)?;
    let mut options = options.iter().map(|option| variant_number(&option.value)).collect::<Option<Vec<_>>>()?;
    options.sort_unstable();
    if !options.contains(&selected) || options.windows(2).any(|pair| pair[0] == pair[1]) { return None; }
    Some(NativeMediaVariants { selected, options })
}

fn is_playback_export(action_id: &str) -> bool {
    matches!(action_id, EXPORT_PLAYBACK_FILE_ACTION_ID | KEEP_PLAYBACK_ARTIFACT_ACTION_ID)
}

fn declared_port_matches(action_id: &str, port: &str) -> bool {
    let playback = semio_plugin::app::MEDIA_PLAYBACK_OUTPUT_PORT;
    if let Some(qualified) = media_file_export_port(action_id) { return qualified == port && port != playback; }
    matches!(action_id, EXPORT_MEDIA_FILE_ACTION_ID | EXPORT_SNAPSHOT_FILE_ACTION_ID)
        || is_playback_export(action_id) && port == playback
}

/// 🎛️ Resolves the agreed defaults from the action roster and its single declared output port.
fn declared_fields<'a>(app: &'a AppDefinition, action_id: &str, variants_allowed: bool) -> Option<([&'a str; 4], MediaType, NativeMediaVariants)> {
    if !is_media_file_export_action(action_id) && !is_playback_export(action_id) && action_id != EXPORT_SNAPSHOT_FILE_ACTION_ID { return None; }
    let mut common: Option<([&str; 4], NativeMediaVariants)> = None;
    for command in app.commands.iter().filter(|command| command.id == action_id) {
        let value = |id| argument(&command.args, id)?.as_str();
        let row = [value("outputPort")?, value("filename")?, value("mediaType")?, value("formatKind")?];
        let variants = if variants_allowed && !is_playback_export(action_id) {
            declared_variants(&command.args)?
        } else { NativeMediaVariants::default() };
        if common.as_ref().is_some_and(|(fields, choices)| fields != &row || choices != &variants) { return None; }
        common = Some((row, variants));
    }
    let ([port, filename, mime, kind], variants) = common?;
    if !declared_port_matches(action_id, port) || port.is_empty() || kind.is_empty() || !portable_name(filename) || !mime_valid(mime) { return None; }
    let mut matches = app.io.ports.iter().filter(|declared| declared.id == port);
    let owner = matches.next()?;
    if matches.next().is_some() || owner.direction != MediaPortDirection::Out { return None; }
    Some(([port, filename, mime, kind], owner.media_type, variants))
}

/// 🎛️ The argument declarations of every action, app command and mode command named `id` — a Save/Open verb may be declared on either side, never both.
fn verb_args<'a>(app: &'a AppDefinition, id: &'a str) -> impl Iterator<Item = &'a [ActionArgDef]> {
    app.actions.iter().chain(app.window_kinds.iter().flat_map(|window| window.actions.iter())).filter(move |action| action.id == id).map(|action| action.args.as_slice())
        .chain(app.commands.iter().chain(app.modes.iter().flat_map(|mode| mode.commands.iter())).filter(move |command| command.id == id).map(|command| command.args.as_slice()))
}

fn argument<'a>(args: &'a [ActionArgDef], id: &str) -> Option<&'a DslValue> {
    let mut fields = args.iter().filter(|arg| arg.id == id);
    let selected = fields.next()?.default.as_ref()?;
    fields.next().is_none().then_some(selected)
}

fn natural_extensions(extension: &str, additional: Option<&str>) -> Vec<String> {
    let mut result = Vec::new();
    for value in std::iter::once(extension).chain(additional.unwrap_or_default().split(',')) {
        let value = value.trim().trim_start_matches('.');
        if !value.is_empty() && value.len() <= 32 && value.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
            let value = value.to_ascii_lowercase();
            if !result.contains(&value) { result.push(value); }
        }
    }
    result
}

fn natural_open_extensions(app: &AppDefinition, extension: &str) -> Vec<String> {
    let additional = verb_args(app, OPEN_ARTIFACT_FILE_ACTION_ID).find_map(|args| argument(args, "openExtensions").and_then(DslValue::as_str));
    natural_extensions(extension, additional)
}

fn natural_reference_declaration(app: &AppDefinition) -> Option<NativeMediaDeclaration> {
    let mut common: Option<(&str, &str, &str, bool)> = None;
    for id in [SAVE_ARTIFACT_FILE_ACTION_ID, OPEN_ARTIFACT_FILE_ACTION_ID] {
        let mut rows = verb_args(app, id).filter(|args| args.iter().any(|arg| arg.id == "formatKind")).peekable();
        rows.peek()?;
        for args in rows {
            let kind = argument(args, "formatKind")?.as_str()?;
            let extension = argument(args, "extension")?.as_str()?;
            let mime = argument(args, "mediaType")?.as_str()?;
            let binary = argument(args, "binary")?.as_bool()?;
            let suffix = extension.strip_prefix('.')?;
            if kind.is_empty() || suffix.is_empty() || suffix.len() > 32 || !suffix.bytes().all(|byte| byte.is_ascii_alphanumeric()) || !mime_valid(mime) { return None; }
            let row = (kind, extension, mime, binary);
            if common.is_some_and(|existing| existing != row) { return None; }
            common = Some(row);
        }
    }
    let (kind, extension, mime, _) = common?;
    if !app.io.export_formats.iter().any(|item| item == kind) || !app.io.import_formats.iter().any(|item| item == kind) { return None; }
    Some(NativeMediaDeclaration { port: NATURAL_FILE_PORT_ID.into(), format_kind: kind.into(), mime: mime.into(),
        media_type: app.io.artifact_media_type, filename: format!("document{extension}"), reference: true, reference_only: true,
        extensions: natural_open_extensions(app, extension), variants: NativeMediaVariants::default() })
}

fn natural_reference(app: &AppDefinition, kind: &str, mime: &str, binary_required: bool, filename_suffix: Option<&str>) -> bool {
    if !app.io.import_formats.iter().any(|format| format == kind) || !app.io.export_formats.iter().any(|format| format == kind) {
        return false;
    }
    let mut extension = None;
    let mut binary = None;
    [SAVE_ARTIFACT_FILE_ACTION_ID, OPEN_ARTIFACT_FILE_ACTION_ID].into_iter().all(|id| {
        let mut declared = verb_args(app, id).peekable();
        declared.peek().is_some() && declared.all(|args| {
            let Some(suffix) = argument(args, "extension").and_then(DslValue::as_str).and_then(|s| s.strip_prefix('.'))
                else { return false; };
            if suffix.is_empty() || !suffix.bytes().all(|byte| byte.is_ascii_alphanumeric())
                || filename_suffix.is_some_and(|expected| !suffix.eq_ignore_ascii_case(expected))
                || extension.is_some_and(|expected| expected != suffix)
            { return false; }
            extension = Some(suffix);
            argument(args, "formatKind").and_then(DslValue::as_str) == Some(kind)
                && argument(args, "mediaType").and_then(DslValue::as_str) == Some(mime)
                && matching_natural_binary(&mut binary, argument(args, "binary").and_then(DslValue::as_bool), binary_required)
        })
    })
}

fn matching_natural_binary(selected: &mut Option<bool>, candidate: Option<bool>, binary_required: bool) -> bool {
    let Some(value) = candidate else { return false; };
    if binary_required && !value || selected.is_some_and(|previous| previous != value) { return false; }
    *selected = Some(value); true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retained_natural_save_accepts_consistent_text_without_weakening_binary_import() {
        let mut selected = None; assert!(matching_natural_binary(&mut selected, Some(false), false)); assert!(matching_natural_binary(&mut selected, Some(false), false));
        assert!(!matching_natural_binary(&mut selected, Some(true), false)); assert!(!matching_natural_binary(&mut None, None, false));
        assert!(!matching_natural_binary(&mut None, Some(false), true)); assert!(matching_natural_binary(&mut None, Some(true), true));
    }

    #[test]
    fn generated_import_requires_exact_binary_natural_declaration() {
        let mut declaration = NativeMediaDeclaration { port: NATURAL_FILE_PORT_ID.into(),
            format_kind: "s.stdio.wav@riff-pcm".into(), mime: "audio/wav".into(),
            media_type: MediaType { class: semio_framework::MediaClass::ThreeD, form: semio_framework::MediaForm::Mesh },
            filename: "audio.wav".into(), reference: true, reference_only: true, extensions: vec!["wav".into()], variants: NativeMediaVariants::default() };
        let kind = "s.stdio.wav@riff-pcm";
        assert!(generated_import_matches(&declaration, kind, "audio/wav", true));
        assert!(!generated_import_matches(&declaration, "s.stdio.wav", "audio/wav", true));
        assert!(!generated_import_matches(&declaration, kind, "audio/wave", true));
        assert!(!generated_import_matches(&declaration, kind, "audio/wav", false));
        declaration.reference = false;
        assert!(!generated_import_matches(&declaration, kind, "audio/wav", true));
        declaration.reference = true;
        declaration.port = "other".into();
        assert!(!generated_import_matches(&declaration, kind, "audio/wav", true));
        declaration.port = NATURAL_FILE_PORT_ID.into();
        declaration.extensions.clear();
        assert!(!generated_import_matches(&declaration, kind, "audio/wav", true));
    }

    #[test]
    fn native_media_variant_accepts_only_declared_canonical_options() {
        use semio_framework::ActionArgOption;
        use semio_plugin::LocalizedLabel;
        let selection = ActionArgDef::select("variant", LocalizedLabel::native("Format", "Format"),
            ["0", "1"].into_iter().map(|value| ActionArgOption::new(
                value, LocalizedLabel::native("Format", "Format"))).collect())
            .default_value(&DslValue::String("0".into()));
        let mut variants = declared_variants(std::slice::from_ref(&selection)).unwrap();
        assert_eq!(variants.selected, 0);
        let args = |value| DslValue::object([("variant".into(), value)]);
        for (value, expected) in [("0", Some(0)), ("1", Some(1)), ("2", None), ("01", None),
            ("+1", None), (" 1", None), ("4294967296", None)] {
            let args = args(DslValue::String(value.into()));
            assert_eq!(variants.select(Some(&args)).then_some(variants.selected), expected, "{value}");
        }
        let numeric = args(DslValue::json_number(1.0));
        assert!(!variants.select(Some(&numeric)));
        assert!(declared_variants(&[selection.clone(), selection]).is_none());
        let mut undeclared = declared_variants(&[]).unwrap();
        assert!(undeclared.select(None));
        assert!(!undeclared.select(Some(&args(DslValue::String("1".into())))));
    }

    #[test]
    fn qualified_media_export_matches_only_its_declared_output() {
        assert!(declared_port_matches("exportMediaFile:geometry:out", "geometry:out"));
        assert!(!declared_port_matches("exportMediaFile:geometry:out", "analysis:out"));
        assert!(declared_port_matches(EXPORT_MEDIA_FILE_ACTION_ID, "geometry:out"));
        assert!(!declared_port_matches("exportMediaFile:", "geometry:out"));
        assert!(!declared_port_matches("other:geometry:out", "geometry:out"));
        let playback = semio_plugin::app::MEDIA_PLAYBACK_OUTPUT_PORT;
        assert!(!declared_port_matches(&format!("exportMediaFile:{playback}"), playback));
        assert!(declared_port_matches(EXPORT_PLAYBACK_FILE_ACTION_ID, playback));
        assert!(declared_port_matches(KEEP_PLAYBACK_ARTIFACT_ACTION_ID, playback));
        assert!(!declared_port_matches(KEEP_PLAYBACK_ARTIFACT_ACTION_ID, "geometry:out"));
        assert!(!declared_port_matches(EXPORT_PLAYBACK_FILE_ACTION_ID, "geometry:out"));
    }

    #[test]
    fn natural_extensions_are_bounded_and_portable() {
        assert_eq!(natural_extensions(".scene", Some(".json, .JSON,.bad/name,.xml")), vec!["scene", "json", "xml"]);
    }

    #[test]
    fn playback_selection_accepts_only_canonical_window_generation() {
        let declaration = NativeMediaDeclaration { port: semio_plugin::app::MEDIA_PLAYBACK_OUTPUT_PORT.into(),
            format_kind: "stdio.wav".into(), mime: "audio/wav".into(),
            media_type: MediaType { class: semio_framework::MediaClass::ThreeD, form: semio_framework::MediaForm::Mesh },
            filename: "audio.wav".into(), reference: false, reference_only: false, extensions: Vec::new(), variants: NativeMediaVariants::default() };
        let args = |generation: DslValue| DslValue::object([
            ("parentDocumentId".into(), DslValue::String("room".into())),
            ("revision".into(), DslValue::String("7".into())),
            ("generation".into(), DslValue::String("3".into())),
            ("variant".into(), DslValue::json_number(1.0)),
            ("windowId".into(), DslValue::String("window:#other".into())),
            ("windowConfigGeneration".into(), generation),
        ]);
        for (text, expected) in [("0", true), ("18446744073709551615", true), ("01", false), ("+1", false), ("18446744073709551616", false)] {
            assert_eq!(declaration.playback_selection(17, &args(DslValue::String(text.into()))).is_some(), expected, "{text}");
        }
        assert!(declaration.playback_selection(17, &args(DslValue::json_number(1.0))).is_none());
    }

}
