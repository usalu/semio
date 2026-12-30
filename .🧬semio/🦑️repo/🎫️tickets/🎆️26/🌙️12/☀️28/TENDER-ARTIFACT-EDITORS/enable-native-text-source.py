from pathlib import Path
p=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements")
bridge=p/"🌉️ProgramBridge/🎯️targets/🧊️wgpu"
decl=bridge/"🧳️wasm-program-exchange/💾️save/🧮️declaration.rs"
host=p/"🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🎨️theme-file-import-and-accessibility/📂️open.rs"

def update(file, pairs):
    text=file.read_text()
    for before, after in pairs:
        assert text.count(before)==1,(file,before)
        text=text.replace(before,after)
    file.write_text(text)

update(decl,[
('    suffix: Option<String>,\n','    suffix: Option<String>,\n    binary: bool,\n    paged_maximum: Option<u32>,\n'),
('''        let suffix = (port == NATURAL_FILE_PORT_ID).then(|| natural_extension(app, kind, mime)).flatten();
        let reference = suffix.is_some();
        if suffix.is_some_and(|ext| !has_extension(filename.as_bytes(), ext)) { return None; }
        if natural && !reference { return None; }
        Some(Self { port: port.into(), format_kind: kind.into(), mime: mime.into(), media_type, filename: filename.into(), suffix: suffix.map(str::to_owned), reference })''','''        let natural_format = (port == NATURAL_FILE_PORT_ID).then(|| natural_extension(app, kind, mime)).flatten();
        let (suffix, binary) = natural_format.unzip();
        let reference = suffix.is_some();
        if suffix.is_some_and(|ext| !has_extension(filename.as_bytes(), ext)) { return None; }
        if natural && !reference { return None; }
        let paged_maximum = (binary == Some(false)).then(|| paged_open_limit(app)).flatten();
        Some(Self { port: port.into(), format_kind: kind.into(), mime: mime.into(), media_type, filename: filename.into(), suffix: suffix.map(str::to_owned), binary: binary.unwrap_or(true), paged_maximum, reference })'''),
('''    /// 🎟️ Selects the mounted ordinary PDF binary source declaration.
    pub fn natural_pdf_source(&self) -> Option<semio_framework::kernel::NaturalSourceWireDeclaration> {
        (self.reference && self.format_kind == "s.stdio.pdf@1.7"
            && self.mime == "application/pdf" && self.extension() == Some("pdf"))
            .then(|| semio_framework::kernel::NaturalSourceWireDeclaration {
                format_kind: self.format_kind.clone(), media_type: self.mime.clone(),
                extension: ".pdf".to_owned(), binary: true,
            })
    }''','''    /// 🎟️ Selects the declared native streaming format and its source extent.
    pub fn natural_source(&self) -> Option<(semio_framework::kernel::NaturalSourceWireDeclaration, u32)> {
        let suffix = self.suffix.as_deref()?;
        let limit = if self.binary {
            (self.format_kind == "s.stdio.pdf@1.7" && self.mime == "application/pdf" && suffix == "pdf").then_some(u32::MAX)
        } else {
            self.paged_maximum
        }?;
        Some((semio_framework::kernel::NaturalSourceWireDeclaration {
            format_kind: self.format_kind.clone(), media_type: self.mime.clone(),
            extension: format!(".{suffix}"), binary: self.binary,
        }, limit))
    }'''),
('''fn natural_extension<'a>(app: &'a AppDefinition, kind: &str, mime: &str) -> Option<&'a str> {''','''fn paged_open_limit(app: &AppDefinition) -> Option<u32> {
    let mut commands = app.commands.iter().filter(|command| command.id == OPEN_ARTIFACT_FILE_ACTION_ID);
    let command = commands.next()?;
    if commands.next().is_some() { return None; }
    u32::try_from(argument(&command.args, "pagedMaximumBytes")?.as_u64()?).ok().filter(|limit| *limit != 0)
}

fn natural_extension<'a>(app: &'a AppDefinition, kind: &str, mime: &str) -> Option<(&'a str, bool)> {'''),
('    }).then_some(extension).flatten()','    }).then(|| extension.zip(binary)).flatten()'),
])
update(bridge/"🌉️program-bridge-entry/🦀️.rs",[
('''    pub async fn import_native_pdf_source(
        &self, app_id: &str, declaration: &NativeMediaDeclaration, source: std::fs::File,''','''    pub async fn import_native_source(
        &self, app_id: &str, declaration: &NativeMediaDeclaration, source: std::fs::File,'''),
('''        let declaration = declaration.natural_pdf_source().ok_or("Open File requires the mounted PDF declaration")?;''','''        let (declaration, maximum) = declaration.natural_source().ok_or("Open File requires the mounted source declaration")?;
        if extent == 0 || extent > maximum { return Err("open-file.inadmissible-extent".into()); }'''),
])
update(host,[
('''    let mut opened = if declaration.natural_pdf_source().is_some() {
        let (file, extent) = open_selected_file(&path, u32::MAX as u64)?;''','''    let mut opened = if let Some((_, maximum)) = declaration.natural_source() {
        let (file, extent) = open_selected_file(&path, u64::from(maximum))?;'''),
('        let imported = program.import_native_pdf_source(','        let imported = program.import_native_source('),
])
