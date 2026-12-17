"""🔢 Bound the mounted Draw protocol to the worker's canonical generation and leases."""
import json
from pathlib import Path

base=Path(".cache/drwa")
output=Path(".cache/drwg")
manifest=json.loads((base/"stage.json").read_bytes())["bases"]
name,=[name for name in manifest if name.endswith("🌳️visible-range/📥️command/🦀️.rs")]
body=(base/"tree"/name).read_text()
point='''    let [authority, request, window] = fields(arguments, ["authority", "request", "windowId"])?;
    Ok((identity(text(window)?)?, decode_range_parts(action, authority, request)?))'''
assert body.count(point)==1
body=body.replace(point,'''    let [authority, request, window] = fields(arguments, ["authority", "request", "windowId"])?;
    let mounted = decode_range_parts(action, authority, request)?;
    mounted.scope.activation_generation()?;
    if let DrawRangeRequest::Commit { candidate } | DrawRangeRequest::Retire { candidate } = &mounted.request {
        if canonical_u64(candidate)? == 0 { return Err(DrawRangeCommandError::Value); }
    }
    Ok((identity(text(window)?)?, mounted))''')
point="pub enum DrawRangeRequest<'a> {"
assert body.count(point)==1
body=body.replace(point,'''impl DrawRangeScope<'_> {
    /// 🔢️ The browser worker publishes its reservation generation as canonical decimal text.
    pub fn activation_generation(&self) -> Result<u64, DrawRangeCommandError> { canonical_u64(self.activation) }
}

'''+point)
point='''fn generation(value: &DslValue) -> Result<u64, DrawRangeCommandError> {
    let value = text(value)?;'''
assert body.count(point)==1
body=body.replace(point,'''fn generation(value: &DslValue) -> Result<u64, DrawRangeCommandError> {
    canonical_u64(text(value)?)
}

fn canonical_u64(value: &str) -> Result<u64, DrawRangeCommandError> {''')
where=output/"tree"/name
where.parent.mkdir(parents=True,exist_ok=True)
with where.open("w") as f:
    f.write(body)
with (output/"stage.json").open("w") as f:
    json.dump(dict(version=1,id="draw-mounted-range-generation",lane="agent",title="Draw Mounted Range Generation",bases={name:manifest[name]},deletes=[]),f,ensure_ascii=False,indent=2)
