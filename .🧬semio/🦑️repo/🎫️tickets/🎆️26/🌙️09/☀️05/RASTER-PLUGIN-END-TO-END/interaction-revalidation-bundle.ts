import assert from "node:assert/strict";

export const path = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs";
export const digest = (text: string) => new Bun.CryptoHasher("sha256").update(text).digest("hex");
export const baseline = "ee27c6b41a45ca632d37695d0be28361ada0ad361401f99b5b45eaad5cde73e1";

export async function buildRevalidation() {
  const original = await Bun.file(path).text();
  assert.equal(digest(original), baseline, "Interaction source changed");
  let candidate = original;
  const replace = (before: string, after: string) => {
    assert.equal(candidate.split(before).length, 2, "Interaction anchor changed: " + before.slice(0, 130));
    candidate = candidate.replace(before, after);
  };
  replace(
    "combined: protocol::InteractionState, origin: InteractionRevalidateOrigin, identity:",
    "combined: protocol::InteractionState, origin: InteractionRevalidateOrigin, overlay: Option<(Option<protocol::InteractionState>, Vec<String>)>, identity:",
  );
  replace(`        let mut stored = self.interaction.interaction_pruned_selection.take().unwrap_or_default();
        let mut injected: Vec<String> = Vec::new();
        if origin == InteractionRevalidateOrigin::DocumentChange {
            for (domain, selection) in std::mem::take(&mut stored) {
                if combined.selection.get(&domain).is_none_or(|current| current.ids.is_empty()) {
                    combined.selection.insert(domain.clone(), selection.clone());
                    injected.push(domain.clone());
                    stored.insert(domain, selection);
                }
            }
        }`, `        let mut injected = HashSet::new();
        if origin == InteractionRevalidateOrigin::DocumentChange {
            for (domain, selection) in self.interaction.interaction_pruned_selection.iter().flatten() {
                if combined.selection.get(domain).is_none_or(|current| current.ids.is_empty()) {
                    combined.selection.insert(domain.clone(), selection.clone());
                    injected.insert(domain.clone());
                }
            }
        }`);
  replace(`        if origin == InteractionRevalidateOrigin::DocumentChange {
            for domain in &injected {
                let restored = original_selection.get(domain).zip(validated.selection.get(domain)).is_some_and(|(wanted, kept)| kept.ids.len() == wanted.ids.len());
                if restored {
                    stored.remove(domain);
                }
            }
            for (domain, selection) in &original_selection {`, `        let mut pruned_updates = BTreeMap::new();
        if origin == InteractionRevalidateOrigin::DocumentChange {
            injected.retain(|domain| {
                !original_selection.get(domain).zip(validated.selection.get(domain)).is_some_and(|(wanted, kept)| kept.ids.len() == wanted.ids.len())
            });
            for (domain, selection) in &original_selection {`);
  replace("                    stored.insert(domain.clone(), selection.clone());", "                    pruned_updates.insert(domain.clone(), selection.clone());");
  replace(`        self.interaction.interaction_pruned_selection = if stored.is_empty() { None } else { Some(stored) };
        let validated = if origin == InteractionRevalidateOrigin::DocumentChange {`, `        let (validated, overlay) = if origin == InteractionRevalidateOrigin::DocumentChange {`);
  replace(`            self.interaction.interaction_leftover_selection = overlay;
            self.interaction.interaction_leftover_ids = leftover_ids;
            pruned
        } else {
            validated
        };
        self.interaction.interaction_hover_owners.retain(|domain, _| validated.hover.contains_key(domain));
        self.interaction.interaction_hover = validated.hover.clone();`, `            (pruned, Some((overlay, leftover_ids)))
        } else {
            (validated, overlay)
        };
        let hover = validated.hover;`);
  replace(`        if origin == InteractionRevalidateOrigin::Pick {
            let readback = interaction_selection_witness(`, `        if origin == InteractionRevalidateOrigin::DocumentChange {
            let mut stored = self.interaction.interaction_pruned_selection.take().unwrap_or_default();
            stored.retain(|domain, _| injected.contains(domain));
            stored.append(&mut pruned_updates);
            self.interaction.interaction_pruned_selection = (!stored.is_empty()).then_some(stored);
        }
        if let Some((overlay, leftover_ids)) = overlay {
            self.interaction.interaction_leftover_selection = overlay;
            self.interaction.interaction_leftover_ids = leftover_ids;
        }
        self.interaction.interaction_hover_owners.retain(|domain, _| hover.contains_key(domain));
        self.interaction.interaction_hover = hover;
        if origin == InteractionRevalidateOrigin::Pick {
            let readback = interaction_selection_witness(`);
  replace("InteractionRevalidateOrigin::DocumentChange, identity).await?;", "InteractionRevalidateOrigin::DocumentChange, None, identity).await?;");
  replace(`        self.interaction.interaction_leftover_selection = overlay;
        self.interaction.interaction_leftover_ids = leftover_ids;
        self.revalidate_and_persist_interaction_state(state, InteractionRevalidateOrigin::Pick, identity).await?;`,
    "        self.revalidate_and_persist_interaction_state(state, InteractionRevalidateOrigin::Pick, Some((overlay, leftover_ids)), identity).await?;");
  replace("self.revalidate_and_persist_interaction_state(state, InteractionRevalidateOrigin::Pick, identity).await?;",
    "self.revalidate_and_persist_interaction_state(state, InteractionRevalidateOrigin::Pick, None, identity).await?;");
  return { path, original, candidate };
}

if (import.meta.main) {
  const result = await buildRevalidation();
  console.log(JSON.stringify({path, baseline, candidate: digest(result.candidate)}));
  if (process.argv.includes("--stdout")) process.stdout.write(result.candidate);
}
