from pathlib import Path
import difflib
path=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/⏯️tool-run/🦀️.rs")
a=path.read_text();b=a
old='if matches!(source,Some(Effect::LoadOperationDocument{..})){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"typed document origin belongs to the publication owner"));}'
new='if source.as_ref().is_some_and(clipboard_protected_raw_effect){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"typed effect authority belongs to the publication owner"));}'
if b.count(old)!=1:raise SystemExit("admission anchor changed")
b=b.replace(old,new,1)
old="if matches!(effects.front(),Some(Effect::LoadOperationDocument{..})){return None}"
new="if effects.front().is_some_and(clipboard_protected_raw_effect){return None}"
if b.count(old)!=1:raise SystemExit("pop anchor changed")
b=b.replace(old,new,1)
anchor="fn tool_original_grant_funds("
helper='''fn clipboard_protected_raw_effect(effect:&Effect)->bool{
    match effect{
        Effect::LoadOperationDocument{..}=>true,
        Effect::InvokeExtension{extension_id,capability,..} if extension_id=="semio.framework" && capability=="clipboard-raster.grant"=>true,
        _=>false,
    }
}

'''
if b.count(anchor)!=1:raise SystemExit("helper anchor changed")
b=b.replace(anchor,helper+anchor,1)
Path(__file__).with_name("clipboard-raw-port-guard.DRAFT.patch").write_text("".join(difflib.unified_diff(a.splitlines(keepends=True),b.splitlines(keepends=True),fromfile="a/"+str(path),tofile="b/"+str(path))))
