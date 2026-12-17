"""🧭 Stage the native packet and worksheet preview scopes."""
import pathlib
import sys

ticket, overlay, xlsx = map(pathlib.Path, sys.argv[1:4])
generated = ticket / "🗑️generated"
out = generated / "paste-route-preview"

authorize = """    /// 🔎 Proves this route is held by the geometry-only pass of the original packet.
    pub fn authorize_preview_route<'route>(
        &'route self,
        owner: &'route PacketCoordinator<ClipboardOctetReader>,
        driver: &OriginalJsonPacketDriver<ClipboardOctetReader>,
        route: PacketRoute,
        effect: &RetainedAllocationEffect<'_>,
    ) -> Result<ScopedPreviewRoute<'route>, ValueError> {
        if route.ordinal >= self.dimensions.cells { return Err(invalid()); }
        let episode = owner.route_preview_episode(driver, route, self.turn, effect)?.ok_or_else(invalid)?;
        Ok(ScopedPreviewRoute {
            route, episode, placement: self.placement, _owner: std::marker::PhantomData,
        })
    }

"""

scope = """/// 📐 Borrows a projected packet coordinate without authoring or moving its cell.
pub struct ScopedPreviewRoute<'a> {
    route: PacketRoute,
    episode: PacketRouteEpisode,
    placement: &'a PastePlacement,
    _owner: std::marker::PhantomData<&'a PacketCoordinator<ClipboardOctetReader>>,
}

impl ScopedPreviewRoute<'_> {
    /// 🧾 Returns the exact source-bound held preview route.
    pub fn packet_route(&self) -> PacketRoute { self.route }

    /// 🪪 Returns the preview traversal episode.
    pub fn episode(&self) -> PacketRouteEpisode { self.episode }

    /// 🔗 Checks the preview against the packet that lent this placement.
    pub fn belongs_to(&self, geometry: &ScopedPasteGeometry<'_>) -> bool {
        std::ptr::eq(self.placement, geometry.placement)
    }

    /// 📍 Selects only scalar targets outside incoming array coverage.
    pub fn included(&self) -> Option<(u32, u32)> {
        (!self.route.excluded).then_some((self.route.row, self.route.column))
    }
}

"""

project = """    /// 📐 Projects the held preview into the same validated destination as authoring.
    pub(super) fn preview_cell(&self, preview: &ScopedPreviewRoute<'_>) -> Result<Option<(u32, u32)>, ValueError> {
        self.project_cell(preview.belongs_to(self.geometry), preview.included())
    }

    fn project_cell(&self, matches: bool, relative: Option<(u32, u32)>) -> Result<Option<(u32, u32)>, ValueError> {
        if !matches {
            return Err(ValueError::invariant("held cell belongs to a different clipboard action"));
        }
        relative.map(|(row, column)| {
            self.key.target.grid.routed_cell(row, column)
                .map_err(|_| ValueError::invariant("held clipboard cell is outside its worksheet rectangle"))
        }).transpose()
    }

"""

for name, source in [("action-packet.rs", overlay / xlsx / "📋️native/action_packet.rs"),
                     ("action-packet-owner.rs", generated / "occupied-set-cell/action-packet.rs")]:
    text = source.read_text()
    marker = "    /// 🎟 Borrows the original octet provider"
    assert text.count(marker) == 1
    text = text.replace(marker, authorize + marker)
    marker = "/// 🧷 Describes the exact held cell"
    assert text.count(marker) == 1
    (out / name).write_text(text.replace(marker, scope + marker))

source = (generated / "worksheet-index-local-turns/worksheet-placement.rs").read_text()
source = source.replace("{ScopedCellRoute, ScopedPasteGeometry}", "{ScopedCellRoute, ScopedPasteGeometry, ScopedPreviewRoute}")
begin = source.index("        if !cell.belongs_to(self.geometry)")
end = source.index("    /// 📑 Borrows", begin)
source = source[:begin] + "        self.project_cell(cell.belongs_to(self.geometry), cell.included())\n    }\n\n" + project + source[end:]
(out / "worksheet-placement.rs").write_text(source)
