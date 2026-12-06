//! 🗺️ Renders a bounded whole graph from its authenticated current generation.

use semio_framework_repo_graph_generation_reader::{current_assembly, public_catalogue::{Catalogue,GraphStoreBackend,ReportConsumer}};
use std::{io::{self,Write}, path::Path, time::Instant};

pub use current_assembly::{requested,Request};
pub use semio_framework_repo_graph_generation_reader::HeadError;
#[cfg(unix)]
pub use current_assembly::{publish_existing_report,publish_existing_report_guarded,report_wait_notice,ReportFailure};

struct Output { bytes: Vec<u8>, limit:usize }

impl Write for Output {
    fn write(&mut self, data:&[u8]) -> io::Result<usize> {
        if data.len()>self.limit.saturating_sub(self.bytes.len()) { return Err(io::ErrorKind::StorageFull.into()); }
        self.bytes.extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

/// 🔑️ Validates the generation and formats the same graph JSON as the existing streamed assembly.
pub fn read(workspace:&Path, budget:&Path, backend:GraphStoreBackend, report:bool, deadline:Instant, cancelled:&dyn Fn()->bool,
    progress:&dyn Fn(&str),publication:Option<ReportConsumer<'_>>) -> Result<Catalogue,HeadError> {
    use current_assembly::OutputScope;
    let scope=if report {OutputScope::WholeReport} else {OutputScope::WholeStdout};
    current_assembly::read(workspace, budget, backend, scope, deadline, cancelled, progress, publication, |frames,manifest,registry,limit,cancelled| {
        let mut output = Output { bytes:Vec::new(),limit };
        super::assembly::reconstruct_current(frames, &mut output, manifest, registry, limit, cancelled)
            .map_err(|status| match status { 130=>HeadError::Cancelled, 2=>HeadError::Corrupt, _=>HeadError::Unsupported })?;
        String::from_utf8(output.bytes).map_err(|_|HeadError::Corrupt)
    })
}

/// 🏷️ Resolves the selected frame under the authenticated generation and its resource leases.
pub fn read_project(workspace:&Path, budget:&Path, backend:GraphStoreBackend, name:&str, report:bool, deadline:Instant,
    cancelled:&dyn Fn()->bool, progress:&dyn Fn(&str),publication:Option<ReportConsumer<'_>>) -> Result<Catalogue,HeadError> {
    current_assembly::read(workspace,budget,backend,current_assembly::OutputScope::Project {name,report},deadline,cancelled,progress,publication,|frame,manifest,_,limit,stop|{
        super::assembly::project_frame::render(frame,manifest,name,limit,stop)
            .map_err(|code|match code {130=>HeadError::Cancelled,2=>HeadError::Corrupt,_=>HeadError::Unsupported})
    })
}
