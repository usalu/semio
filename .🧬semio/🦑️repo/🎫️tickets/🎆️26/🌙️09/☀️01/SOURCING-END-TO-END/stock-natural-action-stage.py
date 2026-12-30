from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[7]
EDITOR = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs")
TRAIT = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs")
trait_anchor = "    const FILE_ACTIONS: &'static [semio_plugin_decl_app::FileActionSpec] = &[];\n"
trait_add = trait_anchor + "\n    /// 🧾️ Exact declared file actions that require the editor's retained reserved-work owner.\n    const ORIGINAL_PAGED_FILE_ACTIONS: &'static [&'static str] = &[];\n"
selector = """fn original_paged_action(port:&str,has_args:bool,opted:&[&str],declared:&[semio_plugin_decl_app::FileActionSpec])->Result<bool,semio_framework_value::ValueError>{
    if !opted.contains(&port){return Ok(false)}
    let mut matching=declared.iter().filter(|item|item.action==port);
    if !has_args||matching.next().is_none_or(|item|item.maximum_bytes==0)||matching.next().is_some(){
        return Err(semio_framework_value::ValueError::invariant("original paged action requires one exact file declaration and arguments"));
    }
    Ok(true)
}

"""
route_anchor = """            return semio_plugin_decl_app::tool_contract::admit_reserved_work::<Self, crate::natural_file_import::NaturalFileImportWork<E>>(
"""
route = """            if let Some(ArtifactReservedToolInput::NaturalPaged { port, args, .. }) = original.input.as_ref() {
                if original_paged_action(port, args.is_some(), E::ORIGINAL_PAGED_FILE_ACTIONS, E::FILE_ACTIONS)? {
                    cx.original_source_parent()?.validate_borrowed_context(cx)?;
                    if !original.source_binding.matches(cx) || original.snapshot_read.try_get().is_none() || original.snapshot_read.lease_identity().is_none() {
                        return Err(semio_framework_value::ValueError::invariant("original paged action requires its retained request and snapshot read").into());
                    }
                    return E::build_reserved_tool_job(request,body,construction,cx);
                }
            }
""" + route_anchor
native_test = """
#[cfg(test)]
mod original_paged_action_tests {
    use super::original_paged_action;
    fn spec(action:&'static str)->semio_plugin_decl_app::FileActionSpec {
        semio_plugin_decl_app::FileActionSpec{action,accept:".csv",media_type:"text/csv",maximum_bytes:200000}
    }
    #[test]
    fn exact_opt_in_preserves_default_and_refuses_ambiguous_declarations() {
        let declared=[spec("stock.import")];
        assert!(matches!(original_paged_action("stock.import",true,&["stock.import"],&declared),Ok(true)));
        assert!(matches!(original_paged_action("stock.import.extra",true,&["stock.import"],&declared),Ok(false)));
        assert!(matches!(original_paged_action("stock.import",true,&[],&declared),Ok(false)));
        assert!(original_paged_action("stock.import",false,&["stock.import"],&declared).is_err());
        assert!(original_paged_action("stock.import",true,&["stock.import"],&[]).is_err());
        assert!(original_paged_action("stock.import",true,&["stock.import"],&[spec("stock.import"),spec("stock.import")]).is_err());
    }
}
"""

def only(s, anchor, replacement):
    if s.count(anchor)!=1: raise RuntimeError("anchor missing or changed: "+anchor[:80])
    return s.replace(anchor,replacement,1)

trait=(ROOT/TRAIT).read_text()
editor=(ROOT/EDITOR).read_text()
new_trait=only(trait,trait_anchor,trait_add)
default_signature = "    fn build_reserved_tool_job(request:&mut Option<ArtifactReservedToolJobRequest<EditorApp<Self>>>,body:&mut Option<Box<dyn semio_plugin_decl_app::tool_contract::ArtifactReservedJob+Send>>,construction:&mut semio_framework_job::OriginalConstructionAdmission,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{"
default_wrapper = """    /// 🧭️ Delegates unclaimed requests to the standard reserved-action owner.
    fn build_reserved_tool_job(request:&mut Option<ArtifactReservedToolJobRequest<EditorApp<Self>>>,body:&mut Option<Box<dyn semio_plugin_decl_app::tool_contract::ArtifactReservedJob+Send>>,construction:&mut semio_framework_job::OriginalConstructionAdmission,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        Self::build_default_reserved_tool_job(request,body,construction,cx)
    }

    /// 📦️ Builds the standard clipboard or natural-file retained work.
    fn build_default_reserved_tool_job(request:&mut Option<ArtifactReservedToolJobRequest<EditorApp<Self>>>,body:&mut Option<Box<dyn semio_plugin_decl_app::tool_contract::ArtifactReservedJob+Send>>,construction:&mut semio_framework_job::OriginalConstructionAdmission,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{"""
new_trait=only(new_trait,default_signature,default_wrapper)
new_editor=only(editor,"impl<E: ArtifactEditor> ArtifactApp for EditorApp<E> {",selector+"impl<E: ArtifactEditor> ArtifactApp for EditorApp<E> {")
new_editor=only(new_editor,route_anchor,route)+native_test
if '--apply' in sys.argv:
    raise SystemExit('Apply disabled: requires frozen-cut confirmation, live source recheck and an actual retained consumer with integration law.')
print('Dry run: both live anchors present; no source files written.')
