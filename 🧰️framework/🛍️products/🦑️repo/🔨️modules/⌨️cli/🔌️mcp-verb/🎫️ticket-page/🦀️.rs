//! 🎫️ Serves live dated pages from the selected repository's ticket aggregate.

use super::{Context, HandlerError, RepoRepository, ResourceContent};
use semio_framework_repo_mcp::{ticket_page::{TicketItem, TicketKey, TicketPage}, Progress};

impl RepoRepository {
    pub(super) fn ticket_page(&self, request: &Context, uri: &str, budget: usize, progress: &Progress<'_>) -> Result<ResourceContent, HandlerError> {
        let (_, root) = self.page_root()?;
        let page = TicketPage::parse(uri, &root)?;
        let progress_error = |_| HandlerError::tool("ticket page progress failed");
        progress.report(request, 0.0, None, "Scanning ticket records").map_err(progress_error)?;
        let after = page.after.as_ref().map(|key| ([key.year, key.month, key.day], key.slug.as_str()));
        let mut scanned = 0u64;
        let mut progress_failed = false;
        let mut items = Vec::with_capacity(page.limit + 1);
        self.context().visit_ticket_page(page.date, after, || {
            if request.is_cancelled() { return false; }
            scanned += 1;
            if scanned % 256 == 0 && progress.report(request, scanned as f64, None, "Scanning ticket records").is_err() {
                progress_failed = true;
            }
            !progress_failed
        }, |ticket| {
            let key = TicketKey { year: ticket.year, month: ticket.month, day: ticket.day, slug: ticket.slug };
            if key.valid() {
                items.push(TicketItem { key, title: ticket.title, status: ticket.status.as_str().into(), goal: ticket.goal });
            }
            items.len() <= page.limit
        });
        if request.is_cancelled() || progress_failed { return Err(HandlerError::tool("ticket page interrupted")); }
        let text = page.render(items, budget)?;
        progress.report(request, scanned as f64 + 1.0, None, "Ticket page ready").map_err(progress_error)?;
        Ok(ResourceContent { uri: uri.into(), mime_type: "application/json".into(), text, blob: String::new() })
    }
}
