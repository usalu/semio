const fs=require("node:fs");
const path=require("node:path");
const [editor,ticket]=process.argv.slice(2);
const destination=path.join(editor,"📄️document/🚚️downloads/🦀️.rs");
const source=fs.readFileSync(destination,"utf8");
const check=path.join(ticket,"pdf-output-bundle-atomic-check.cjs");
const checker=fs.readFileSync(check,"utf8");
const before=source.match(/^#\[derive\(Default\)\]\npub struct OutputBundle[\s\S]+?\n\}\n\nimpl OutputBundle \{[\s\S]+?\n\}/m)?.[0];
if(!before?.includes("self.single.take().into_iter().chain([file])"))throw Error("PDF bundle source changed");
const after=`#[derive(Default)]
pub struct OutputBundle {
    state: OutputState,
}

#[derive(Default)]
enum OutputState {
    #[default]
    Empty,
    Single(OutputFile),
    Archive(ZipWriter),
}

impl OutputBundle {
    pub fn push(&mut self, file: OutputFile) -> Result<(), Fault> {
        let append = |archive: &mut ZipWriter, file: &OutputFile| archive.add(&file.name, &file.bytes).map_err(|error| fault(format!("{error:?}")));
        match &mut self.state {
            OutputState::Empty => self.state = OutputState::Single(file),
            OutputState::Single(first) => {
                let mut archive = ZipWriter::new();
                append(&mut archive, first)?;
                append(&mut archive, &file)?;
                self.state = OutputState::Archive(archive);
            }
            OutputState::Archive(archive) => append(archive, &file)?,
        }
        Ok(())
    }

    /// 📦️ The one download of every pushed file: the file itself, or all of them as \`archive_name\`; \`None\` without a file.
    pub fn download(self, archive_name: &str) -> Result<Option<ArtifactDownloadOutput>, Fault> {
        match self.state {
            OutputState::Empty => Ok(None),
            OutputState::Single(file) => paged_download(file).map(Some),
            OutputState::Archive(archive) => {
                let bytes = archive.finish().map_err(|error| fault(format!("{error:?}")))?;
                paged_download(OutputFile { name: archive_name.to_owned(), mime_type: "application/zip", bytes }).map(Some)
            }
        }
    }
}`;
const testMarker="bundle,implementation,";
if(!checker.includes(testMarker))throw Error("Bundle checker changed");
fs.writeFileSync(destination,source.replace(before,after));
fs.writeFileSync(check,checker.replace(testMarker,
    'bundle,source.match(/^#\\[derive\\(Default\\)\\]\\nenum OutputState \\{[\\s\\S]+?\\n\\}/m)?.[0]??"",implementation,')
    .replace("#![allow(dead_code)]","#![allow(dead_code, unused_mut)]"));
