"""🔏️ One record digest unit encodes one buffer of canonical bytes instead of one encoder step, the effective digest one
block of its supersession frames: python3 apply.py --root <tree> [--width N] [--check]."""
import pathlib, subprocess, sys

here = pathlib.Path(__file__).resolve().parent
root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1]).resolve()
check = "--check" in sys.argv
width = int(sys.argv[sys.argv.index("--width") + 1]) if "--width" in sys.argv else 512
store = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store"
folder = store / "🧵️canonical-edit/🔏️borrowed-digest"
source, test, ledger = folder / "🦀️.rs", folder / "🧪️.rs", store / "📒️ledger/🔏️digest/🦀️.rs"
planned = {}


def sub(path, old, new):
    text = planned.get(path) or path.read_text()
    if new in text:
        return
    assert text.count(old) == 1, (str(path), old[:80], text.count(old))
    planned[path] = text.replace(old, new)


text = source.read_text()
if "ARTIFACT_CANONICAL_RECORD_UNIT_BYTES" not in text:
    sub(source, "/// 🎟️ The most canonical encoder steps one record digest unit batches inside its grant.\nconst ARTIFACT_CANONICAL_RECORD_UNIT_STEPS:usize=64;",
        f"/// 🎟️ The canonical bytes one record digest unit encodes into its buffer inside its grant.\nconst ARTIFACT_CANONICAL_RECORD_UNIT_BYTES:usize={width};")
    sub(source, " pub fn advance(&mut self,source:&(impl ArtifactCanonicalJson+?Sized),domain:&[u8],prefix:&[u8],grant:RetainedCloneGrant)->semio_framework_value::RetainedWorkOutcome{\n",
        " pub fn advance(&mut self,source:&(impl ArtifactCanonicalJson+?Sized),domain:&[u8],prefix:&[u8],grant:RetainedCloneGrant)->semio_framework_value::RetainedWorkOutcome{self.advance_units::<ARTIFACT_CANONICAL_RECORD_UNIT_BYTES>(source,domain,prefix,grant)}\n"
        " /// 📦️ [`Self::advance`] with `WIDTH` bytes to a unit: one item, its bytes charged as copied, never more than the grant.\n"
        " fn advance_units<const WIDTH:usize>(&mut self,source:&(impl ArtifactCanonicalJson+?Sized),domain:&[u8],prefix:&[u8],grant:RetainedCloneGrant)->semio_framework_value::RetainedWorkOutcome{\n")
    current = planned[source]
    start = current.index("  let mut output=[0];let mut total")
    end = current.index("  Ok(RetainedCloneStep::Progress(total))\n", start)
    planned[source] = current[:start] + (
        "  let counting=self.phase==0;let mut output=[0;WIDTH];let mut filled=0;let mut total=RetainedCloneProgress::default();\n"
        "  while filled<WIDTH{\n"
        "   let left=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:grant.maximum_copy_bytes.saturating_sub(total.copied_bytes),maximum_capacity_bytes:grant.maximum_capacity_bytes.saturating_sub(total.retained_capacity_bytes),maximum_release_bytes:grant.maximum_release_bytes.saturating_sub(total.released_bytes),..grant};\n"
        "   if !retained_clone_grant_admits(left,self.cursor.next_encode_demand()){break}\n"
        "   let step=self.cursor.encode_chunk_admitted(source,&mut output[filled..],left).map_err(|error|error.reason)?;\n"
        "   filled+=step.written_bytes;let progress=step.ownership.progress();total=total.saturating_add(progress);\n"
        "   if matches!(step.ownership,RetainedCloneStep::Complete(_)){self.phase=if counting{1}else{4};break}\n"
        "   if progress==RetainedCloneProgress::default(){break}\n"
        "  }\n"
        "  total.copied_items=total.copied_items.min(1);\n"
        "  if counting{self.length=self.length.checked_add(filled as u64).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,\"canonical record byte extent overflow\"))?}else{self.hash.update(&output[..filled])}\n"
    ) + current[end:]
tests = test.read_text()
if "bulk_record_digest_matches_portable_oracle" not in tests:
    planned[test] = tests + (here / "law.rs").read_text()
sub(ledger, "  let byte=if self.phase==0{with_operation_identity", "  for _ in 0..NATIVE_EDIT_DIGEST_UNIT_BYTES{\n  let byte=if self.phase==0{with_operation_identity")
current = planned.get(ledger) or ledger.read_text()
old = "  match byte{None=>self.row+=1,Some(Some(byte))=>{self.hash.update(&[byte]);self.offset+=1},Some(None)=>{"
if old in current:
    start = current.index(old)
    end = current.index("  Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})\n  })();", start)
    line = current[start:end].rstrip("\n")
    assert line.endswith("}}}"), line[-60:]
    line = line.replace(old, "  match byte{None=>{self.row+=1;break},Some(Some(byte))=>{self.hash.update(&[byte]);self.offset+=1},Some(None)=>{")
    line = line[:-2] + ";break}}\n  }\n"
    planned[ledger] = current[:start] + line + current[end:]
fixture = folder / "🔣️bulk.json"
missing = not fixture.exists()
if check:
    print(f"would write {len(planned) + missing} files" if planned or missing else "applied already")
    sys.exit()
for path, content in planned.items():
    path.write_text(content)
if missing:
    subprocess.run([sys.executable, str(here / "gen-fixture.py"), str(fixture)], check=True)
print(f"wrote {len(planned) + missing} files, width {width}")
