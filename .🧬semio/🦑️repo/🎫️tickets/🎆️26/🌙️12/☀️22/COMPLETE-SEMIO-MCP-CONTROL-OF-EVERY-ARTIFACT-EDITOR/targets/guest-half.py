"""🎯️ Only the guest half of the pick-target listing (the `targets` state part), for a tree that already holds the gateway half:
python3 guest-half.py <tree>. Nothing is written unless both anchors fit; a second run writes nothing."""
import pathlib, sys

ROOT = pathlib.Path(sys.argv[1])
INSTANCE = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/"
writes = {}


def edit(path, old, new):
    text = writes.get(path, (ROOT / path).read_text())
    if new in text:
        return
    assert text.count(old) == 1, (path[-60:], text.count(old), old[:80])
    writes[path] = text.replace(old, new)


edit(INSTANCE + '🖼️render/📥️staging/🧭️interaction/🦀️.rs', '''    /// 🗺️ `A::interaction_topology` for the LIVE document generation''', '''    /// 🎯️ The `targets` state part: the pick targets of every declared domain as UTF-8 JSON, from the source `selectAll`
    /// reads. A `uiTree` domain has targets only once a tree body was rendered, and `pathDelimited` ids cannot be enumerated.
    pub async fn interaction_targets(&mut self) -> Result<String, Fault> {
        let quoted = |text: &String| semio_framework_pack_json::to_json_string(text);
        let mut domains = Vec::new();
        for def in self.tools.registry.interactions().await.cloned().collect::<Vec<_>>() {
            let (hierarchy, topology) = match &def.hierarchy {
                protocol::HierarchyProvider::Flat => ("flat", self.resolve_domain_universe(&def, std::iter::empty()).await?),
                protocol::HierarchyProvider::Topology => ("topology", self.resolve_domain_universe(&def, std::iter::empty()).await?),
                protocol::HierarchyProvider::UiTree => ("uiTree", self.resolve_domain_universe(&def, std::iter::empty()).await?),
                protocol::HierarchyProvider::PathDelimited { .. } => ("pathDelimited", protocol::DomainTopology::default()),
            };
            let granularities = def.granularities.iter().map(|granularity| quoted(&granularity.id)).collect::<Vec<_>>().join(",");
            let targets = topology.ordered.iter().map(|node| format!("{{\\"id\\":{},\\"granularity\\":{},\\"parent\\":{}}}", quoted(&node.id), quoted(&node.granularity), semio_framework_pack_json::to_json_string(&node.parent))).collect::<Vec<_>>().join(",");
            domains.push(format!("{{\\"domainId\\":{},\\"hierarchy\\":\\"{hierarchy}\\",\\"granularities\\":[{granularities}],\\"targets\\":[{targets}]}}", quoted(&def.id)));
        }
        Ok(format!("{{\\"domains\\":[{}]}}", domains.join(",")))
    }

    /// 🗺️ `A::interaction_topology` for the LIVE document generation''')

edit(INSTANCE + '🔌️plugin-app-impl/🦀️.rs', '''            "config" => json(self.stores.config_store.snapshot_json())?.into_bytes(),''', '''            "targets" => self.render_ctx().interaction_targets().await?.into_bytes(),
            "config" => json(self.stores.config_store.snapshot_json())?.into_bytes(),''')

for path, text in writes.items():
    (ROOT / path).write_text(text)
print("applied", len(writes), "files")
