"""🧭 Stage a geometry-only packet route over the checked coordinator sources."""
import hashlib
import json
import pathlib
import sys

ticket, overlay, xlsx = map(pathlib.Path, sys.argv[1:4])
generated = ticket / "🗑️generated"
output = generated / "paste-route-preview"
output.mkdir(exist_ok=True)
root = overlay / xlsx

place = """    /// 🔎 Starts a geometry-only pass that leaves every staged cell in its original slot.
    pub fn route_preview_begin(
        &mut self,
        packet: &OriginalJsonPacketDriver<S>,
        turn: OriginalJsonTurn<'_, S>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        self.begin_route(packet, true, turn, effect)
    }

    fn begin_route(
        &mut self,
        packet: &OriginalJsonPacketDriver<S>,
        preview: bool,
        turn: OriginalJsonTurn<'_, S>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {"""
advance = """    /// 🏁 Authenticates completion of this source-bound geometry pass.
    pub fn route_preview_complete_episode(
        &self, packet: &OriginalJsonPacketDriver<S>, turn: OriginalJsonTurn<'_, S>,
        effect: &RetainedAllocationEffect<'_>,
    ) -> Result<Option<PacketRouteEpisode>, ValueError> {
        self.check(packet, turn, effect)?;
        let stage = self.stage.as_ref().filter(|stage| stage.ready()).ok_or_else(bad)?;
        let complete = self.cell.is_none() && self.route.as_ref().is_some_and(|route| {
            route.preview && route.ordinal == stage.len() && route.held.is_none()
                && route.position.is_none() && route.covered.is_none() && !route.taken
        });
        Ok(complete.then_some(PacketRouteEpisode(self.route_serial)))
    }

    /// 📍 Identifies a held preview without exposing it through the authoring route.
    pub fn route_preview_episode(
        &self, packet: &OriginalJsonPacketDriver<S>, expected: PacketRoute,
        turn: OriginalJsonTurn<'_, S>, effect: &RetainedAllocationEffect<'_>,
    ) -> Result<Option<PacketRouteEpisode>, ValueError> {
        self.check(packet, turn, effect)?;
        Ok(self.route.as_ref().filter(|r| r.preview && r.held == Some(expected)).map(|r| EPISODE))
    }

"""
ack = """    /// 🤝 Returns the held geometry after its coordinate has been settled.
    pub fn route_preview_ack(
        &mut self,
        packet: &OriginalJsonPacketDriver<S>,
        expected: PacketRoute,
        episode: PacketRouteEpisode,
        turn: OriginalJsonTurn<'_, S>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        self.ack_route(packet, expected, Some(episode), turn, effect)
    }

    fn ack_route(
        &mut self,
        packet: &OriginalJsonPacketDriver<S>,
        expected: PacketRoute,
        preview: Option<PacketRouteEpisode>,
        turn: OriginalJsonTurn<'_, S>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {"""

def replace_once(source, old, new):
    assert source.count(old) == 1, old
    return source.replace(old, new, 1)


def stage_coordinator(source):
    episode = "PacketRouteEpisode(self.route_serial)"
    source = replace_once(source, "struct RelativeRoute {", "struct RelativeRoute {\n    preview: bool,")
    marker = "    pub fn route_begin("
    start = source.index(marker)
    boundary = source.index("        let before", start)
    head = source[start:boundary]
    assert head.endswith(" {\n")
    source = source[:start] + head + "        self.begin_route(packet, false, turn, effect)\n    }\n\n" + place + "\n" + source[boundary:]
    mark = "self.route = Some(RelativeRoute {\n"
    source = replace_once(source, mark, mark + "                preview,\n")
    assert source.count("r.held == Some(expected)") == 2
    source = source.replace("r.held == Some(expected)", "!r.preview && r.held == Some(expected)")
    marker = "    /// 🤝 Advances only the currently held result"
    start = source.index(marker)
    source = source[:start] + advance.replace("EPISODE", episode) + source[start:]
    marker = "    pub fn route_ack("
    start = source.index(marker)
    boundary = source.index("        let before", start)
    head = source[start:boundary]
    source = source[:start] + head + "        self.ack_route(packet, expected, None, turn, effect)\n    }\n\n" + ack + "\n" + source[boundary:]
    source = replace_once(source, "if held != expected || (!held.excluded && !route.taken) {",
                          "if held != expected || route.preview != preview.is_some()\n"
                          + f"                || preview.is_some_and(|episode| episode != {episode})\n"
                          + "                || (!route.preview && !held.excluded && !route.taken)\n            {")
    source = replace_once(source, "if held.excluded || held.ordinal != ordinal || route.taken {",
                          "if route.preview || held.excluded || held.ordinal != ordinal || route.taken {")
    return source


coordinator_path = root / "📋️packet/coordinator.rs"
coordinator = coordinator_path.read_text()
candidate = stage_coordinator(coordinator)
(output / "coordinator.rs").write_text(candidate)
fixture_path = generated / "route-episode/fixture-coordinator.rs"
fixture_coordinator = fixture_path.read_text()
route_begin = "    /// 🌱 Begins one source-bound sequential relative route"
route_end = "    /// 👁️ Borrows the exact retained source proof"
fixture_start = fixture_coordinator.index(route_begin.strip())
fixture_end = fixture_coordinator.index(route_end.strip(), fixture_start)
candidate_start = candidate.index(route_begin)
candidate_end = candidate.index(route_end, candidate_start)
adapted = fixture_coordinator[:fixture_start] + candidate[candidate_start:candidate_end].strip() + "\n " + fixture_coordinator[fixture_end:]
layout = candidate[candidate.index("struct RelativeRoute {"):candidate.index("/// 📍 A stored ordinal")]
start = adapted.index("struct RelativeRoute{")
end = adapted.index("\n",start)
adapted = adapted[:start] + layout + adapted[end:]
(output / "fixture-coordinator.rs").write_text(adapted)
fixture = (generated / "route-episode/fixture.rs").read_text()
for name in ["fixture-coordinator.rs", "worksheet-index-turn.rs", "worksheet-presence-turn.rs", "worksheet-index-child.rs", "worksheet-placement.rs", "worksheet-presence.rs"]:
    if name == "fixture-coordinator.rs":
        reference = f'#[path="{fixture_path.resolve()}"]'
        fixture = replace_once(fixture, reference, f'#[path="{name}"]')
    else:
        fixture = replace_once(fixture, f'#[path="{name}"]', f'#[path="../route-episode/{name}"]')
(output / "fixture.rs").write_text(fixture)
(output / "source.json").write_text(json.dumps({
    "coordinator": {"file": str(coordinator_path.relative_to(root)), "sha256": hashlib.sha256(coordinator.encode()).hexdigest()},
    "fixture_coordinator": {"file": str(fixture_path.relative_to(generated)), "sha256": hashlib.sha256(fixture_coordinator.encode()).hexdigest()},
}, indent=2, ensure_ascii=False) + "\n")
