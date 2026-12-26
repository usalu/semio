#!/usr/bin/env python3
"""🖼️ Draw's vector:out export prepares its own scene when no mounted window has rendered one (a headless guest never does),
with its law. draw-vector-export.py [--check] [<root>]; usable more than once."""
import os, sys
check = '--check' in sys.argv
root = next((a for a in sys.argv[1:] if not a.startswith('--')), '/Users/ueli/Documents/semio')
F = os.path.join(root, '✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs')
s = open(F, encoding='utf8').read(); before = s
old = '    let plan = plan.ok_or_else(|| fail("the drawing scene is still preparing".into()))?;\n'
if 'fn prepare_vector_plan' not in s:
    assert s.count(old) == 1, 'anchor: drawing_vector_media'
    s = s.replace(old, '''    let prepared;
    let plan = match plan {
        Some(plan) => plan,
        None => {
            prepared = prepare_vector_plan(document).map_err(fail)?;
            &prepared
        }
    };
''')
    at = s.index('/// 🧵️ Runs the work-granted SVG writer over a completed plan')
    s = s[:at] + '''/// 🧱️ Prepares the vector plan of a drawing no mounted window has rendered, in finite turns, and retires the job's owners.
fn prepare_vector_plan(document: &DrawingSnapshot) -> Result<semio_s_artifact_draw_drawing_scene::preparation::DocumentScenePlan, String> {
    use semio_framework_pixels::{BlockingTurns, EffectTurns};
    use semio_framework_value::RetainedCloneGrant;
    use semio_framework_value_persistent::work::RetainedWorkLedger;
    use semio_s_artifact_draw_drawing_scene::preparation::DocumentVectorJob;
    let authority = RetainedCloneGrant { maximum_items: 1 << 16, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 25, maximum_release_bytes: 1 << 26, maximum_depth: 256 };
    let mut job = DocumentVectorJob::new(document, Default::default(), Default::default()).map_err(|error| error.to_string())?;
    let mut done = false;
    for _ in 0..1_000_000 {
        let progress = BlockingTurns::new(1 << 24)
            .turn(authority, |effect| job.advance(4096, &mut RetainedWorkLedger::new(authority), effect))
            .map_err(|error| error.to_string())?
            .map_err(|error| error.to_string())?;
        if progress.done {
            done = true;
            break;
        }
    }
    let (mut closing, plan) = job.into_retirement();
    for _ in 0..2_000_000 {
        if closing.terminal_is_empty() {
            break;
        }
        let body = authority.maximum_copy_bytes;
        let demand = closing.next_demand(body).map_err(|error| error.to_string())?;
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        BlockingTurns::new(1 << 24).turn(grant, |effect| drop(closing.close_step(body, effect))).map_err(|error| error.to_string())?;
    }
    if !closing.terminal_is_empty() {
        return Err("the drawing scene did not retire".into());
    }
    plan.filter(|_| done).ok_or_else(|| "the drawing scene did not finish preparing".to_string())
}

''' + s[at:]
    s = s.rstrip('\n') + '''

#[cfg(test)]
mod vector_media_laws {
    use super::*;

    /// 🖼️ LAW: a drawing no window has rendered still exports its vector media.
    #[test]
    fn a_drawing_without_a_rendered_window_exports_its_vector_media() {
        let document = semio_s_artifact_draw_drawing_model::default_drawing_document("empty", None);
        let media = drawing_vector_media(None, &document).expect("vector media");
        assert!(matches!(&media.payload, MediaPayload::Structured { json, .. } if json.contains("<svg")));
    }
}
'''
if s != before:
    print('would write' if check else 'wrote', F)
    if not check:
        open(F, 'w', encoding='utf8').write(s)
