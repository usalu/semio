"""Moves the mounted drawing fixture into one test-support crate with non-generic drivers and puts the archive laws on them. `check` writes nothing."""
import json
import os
import re
import sys

ROOT = os.path.abspath(__file__).split("/.🧬semio/")[0]
ARTIFACT = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing"
EDITOR = f"{ARTIFACT}/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor"
TESTS = f"{EDITOR}/🧪️tests"
STEM = "semio-s-artifact-draw-drawing-editor"
NAME = f"{STEM}-test-support"
SUPPORT = f"{EDITOR}/🧰️test-support"
PRELUDE = f"{TESTS}/🔬️unit/🧬️prelude/🦀️.rs"
ARCHIVE = f"{TESTS}/🔬️archive-load/🦀️.rs"
CONSUMERS = {"archive-tests": "🥣️companion", "gesture-tests": "🍱️companion-4", "command-tests": "🍛️companion-5",
             "surface-tests": "🍜️companion-6", "tests-2": "🍰️companion-2", "tests-3": "🍲️companion-3"}
files, problems = {}, []


def read(path):
    if path not in files:
        with open(f"{ROOT}/{path}", encoding="utf-8") as source:
            files[path] = source.read()
    return files[path]


def replace(path, old, new):
    if read(path).count(old) != 1:
        problems.append(f"{path}: {read(path).count(old)} times {old[:90]!r}")
        return
    files[path] = files[path].replace(old, new)


def create(path, body):
    if os.path.exists(f"{ROOT}/{path}"):
        problems.append(f"{path}: exists already")
    files[path] = body


DRIVERS = '''
    /// ⏳️ One boxed driver: the caller sees its output, never the mounted app's future.
    pub type Turn<'a, T> = std::pin::Pin<Box<dyn std::future::Future<Output = T> + 'a>>;

    const POLICY: semio_plugin::MountedOwnerPolicyV1 = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;

    fn said<T, E: std::fmt::Debug>(result: Result<T, E>) -> Result<T, String> {
        result.map_err(|error| format!("{error:?}"))
    }

    /// 🚗️ Non-generic drivers of the mounted drawing: everything generic over the app is instantiated here, once.
    impl DrawingAppFixture {
        pub fn dispatch<'a>(&'a mut self, command: &'a DrawingCommand, meta: &'a ActionMeta) -> Turn<'a, Result<semio_plugin::InvocationResult, String>> {
            Box::pin(async move { said(artifact_laws::dispatch_original_fixture_command(&mut self.0, command, meta, POLICY, &mut artifact_laws::fixture_identity(), self.1.cx()).await) })
        }

        pub fn settle(&mut self, instance: u32) -> Turn<'_, Result<artifact_laws::TypedOperationFixtureReceipt, String>> {
            Box::pin(async move { said(artifact_laws::settle_registered_typed_operation(&mut self.0, instance, POLICY, &mut artifact_laws::fixture_identity(), self.1.cx()).await) })
        }

        pub fn action<'a>(&'a mut self, action: &'a str, meta: &'a ActionMeta) -> Turn<'a, Result<semio_plugin::InvocationResult, String>> {
            Box::pin(async move { said(artifact_laws::dispatch_fixture_action(&mut self.0, action, None, meta, &mut artifact_laws::fixture_identity(), self.1.cx(), POLICY.close).await) })
        }

        pub fn admitted(&mut self, admitted: semio_plugin::InvocationResult) -> Turn<'_, Result<semio_plugin::InvocationResult, String>> {
            Box::pin(async move { said(artifact_laws::settle_framework_reserved_admission(&mut self.0, admitted, self.1.cx()).await) })
        }

        pub fn grant(&mut self) -> semio_framework_value::retained_clone::RetainedCloneGrant {
            self.1.cx().retained_grant()
        }

        pub fn renew(&mut self, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<(), String> {
            self.renew_with(artifact_laws::OriginalFixtureCaller::turn_fuel(), grant)
        }

        pub fn renew_with(&mut self, fuel: u64, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<(), String> {
            said(artifact_laws::fixture_renew_turn(self.1.cx(), fuel, grant))
        }

        pub fn publish(&mut self) -> Turn<'_, Result<(), String>> {
            Box::pin(async move { said(self.0.advance_typed_operation_publication(&mut artifact_laws::fixture_identity(), self.1.cx()).await.map(|_| ())) })
        }

        pub fn maintain(&mut self) -> Result<(), String> {
            said(PluginApp::maintenance_step(&mut self.0, self.1.cx(), POLICY.maintenance).map(|_| ()))
        }

        pub fn admit_archive(&mut self, operation: u64, archive: semio_os_kernel::DocumentArchivePack) -> Result<(), String> {
            said(artifact_laws::admit_document_archive_load(&mut self.0, operation, archive, self.1.cx()))
        }

        pub fn poll_archive(&mut self, operation: u64) -> Turn<'_, Result<semio_os_kernel::DocumentArchiveLoadStatus, String>> {
            Box::pin(async move { said(PluginApp::poll_document_archive_load(&mut self.0, operation, &mut artifact_laws::fixture_identity(), self.1.cx()).await) })
        }

        pub fn acknowledge_archive(&mut self, operation: u64) -> Result<(), String> {
            said(PluginApp::acknowledge_document_archive_load(&mut self.0, operation))
        }

        pub fn take_result_page(&mut self, instance: u32) -> Result<Option<(semio_plugin::app::TypedOperationResultLane, Vec<u8>)>, String> {
            let Some(mut page) = said(artifact_laws::take_fixture_result_page(&mut self.0, instance, POLICY.preparation, self.1.cx()))? else { return Ok(None) };
            let taken = (page.lane, page.bytes().to_vec());
            said(artifact_laws::close_fixture_result_page(&mut page, POLICY.close, self.1.cx()))?;
            Ok(Some(taken))
        }

        pub fn take_completion(&mut self) -> Turn<'_, Result<bool, String>> {
            Box::pin(async move { said(PluginApp::take_typed_operation_completion(&mut self.0).await.map(|completion| completion.is_some())) })
        }

        pub fn diagnostic(&self) -> String {
            PluginApp::typed_operation_diagnostic(&self.0)
        }

        pub fn fuel_remaining(&mut self) -> u64 {
            self.1.cx().fuel_remaining()
        }

        pub fn close(&mut self) -> Result<(), String> {
            said(artifact_laws::close_registered_fixture_app(&mut self.0, POLICY, self.1.cx()).map(|_| ()))
        }

        pub fn close_terminal_is_empty(&self) -> bool {
            PluginApp::close_terminal_is_empty(&self.0)
        }

        pub fn bind_instance_id(&mut self, instance: u32) -> Turn<'_, ()> {
            Box::pin(async move { self.0.bind_instance_id(instance).await })
        }

        pub fn snapshot(&self) -> Result<semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot, semio_plugin::Fault> {
            self.0.snapshot()
        }

        pub fn snapshot_ref(&self) -> &semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot {
            self.0.snapshot_ref()
        }

        pub fn document_pack(&self) -> Turn<'_, Result<semio_os_kernel::os_store::serialization::ArtifactPackFiles, semio_plugin::Fault>> {
            Box::pin(async move { PluginApp::document_pack(&self.0).await })
        }
    }
'''

prelude = read(PRELUDE)
block = re.search(r"^pub mod context \{\n(.*?)^\}\n", prelude, re.S | re.M)
if block is None:
    problems.append("the prelude has no context module")
else:
    body = block.group(1).replace("    use semio_plugin::artifact_app_laws::{meta, new_app_with_registry};\n",
                                  "    use semio_plugin::artifact_app_laws::{self as artifact_laws, meta, new_app_with_registry};\n")
    if "artifact_app_laws::{self as artifact_laws, meta" not in body:
        problems.append("the context module imports the laws differently")
    create(f"{SUPPORT}/🦀️.rs", "//! 🧰️ Test support of the drawing editor: the mounted app, instantiated once, behind non-generic drivers.\n\n"
           "#![recursion_limit = \"256\"]\n#![allow(unused_imports)]\n\npub mod context {\n" + body + DRIVERS + "}\n")
    files[PRELUDE] = prelude.replace(block.group(0), "pub use semio_s_artifact_draw_drawing_editor_test_support::context;\n")

archive_manifest = read(f"{TESTS}/🥣️companion/📦️packages/🦀️rust/Cargo.toml")
manifest = archive_manifest.replace('path = "../../../', 'path = "../../').replace('path = "../../🦀️.rs"', 'path = "../../🦀️.rs"')
manifest = archive_manifest.replace("../../../../../../../../../", "../../../../../../../../").replace('path = "../../../../../../../../../../../../../../', 'path = "../../../../../../../../../../../../../')
manifest = re.sub(r'path = "((?:\.\./){10,})', lambda found: 'path = "' + found.group(1)[3:], archive_manifest)
manifest = manifest.replace('workspace = "../../../../../../../../.."', 'workspace = "../../../../../../../.."')
manifest = manifest.replace('path = "../../../../../../../../../📦️packages/🦀️rust"', 'path = "../../../../../../../../📦️packages/🦀️rust"')
manifest = manifest.replace(f'name = "{STEM}-archive-tests"', f'name = "{NAME}"').replace("[dev-dependencies]", "[dependencies]")
manifest = re.sub(r'^description = ".*"$', 'description = "Test support of the drawing editor: the mounted app behind non-generic drivers"', manifest, flags=re.M)
create(f"{SUPPORT}/📦️packages/🦀️rust/Cargo.toml", manifest)

for suffix, folder in CONSUMERS.items():
    path = f"{TESTS}/{folder}/📦️packages/🦀️rust/Cargo.toml"
    replace(path, "[dev-dependencies]\n", f'[dev-dependencies]\n{NAME} = {{ path = "../../../../🧰️test-support/📦️packages/🦀️rust" }}\n')

member = '    "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/{}/📦️packages/🦀️rust",\n'
replace(f"{ARTIFACT}/Cargo.toml", member.format("🧪️tests/🥣️companion"), member.format("🧪️tests/🥣️companion") + member.format("🧰️test-support"))

lock_path = f"{ARTIFACT}/Cargo.lock"


def entry(name):
    found = re.search(rf'\[\[package\]\]\nname = "{name}"\n.*?\n\]\n', read(lock_path), re.S)
    if found is None:
        problems.append(f"{lock_path}: no entry of {name}")
        return None
    return found.group(0)


source_entry = entry(f"{STEM}-archive-tests")
if source_entry:
    support_entry = source_entry.replace(f'name = "{STEM}-archive-tests"', f'name = "{NAME}"')
    for suffix in CONSUMERS:
        before = entry(f"{STEM}-{suffix}")
        if before:
            head, rest = before.split("dependencies = [\n", 1)
            names = sorted(rest.rstrip("]\n").split("\n") + [f' "{NAME}",'], key=lambda line: line.strip(' ",'))
            replace(lock_path, before, head + "dependencies = [\n" + "\n".join(names) + "\n]\n")
    later = [found for found in re.finditer(r'\[\[package\]\]\nname = "([^"]+)"\n', files[lock_path]) if found.group(1) > NAME]
    files[lock_path] = files[lock_path][:later[0].start()] + support_entry + "\n" + files[lock_path][later[0].start():]

listing = f"{ARTIFACT}/📦️packages/🦀️rust/📋️native/🔣️.json"
replace(listing, f'    {{\n      "name": "{STEM}-archive-tests",',
        f'    {{\n      "name": "{NAME}",\n      "manifest": "{SUPPORT[len(ARTIFACT) + 1:]}/📦️packages/🦀️rust/Cargo.toml",\n      "check": true,\n      "test": false\n    }},\n    {{\n      "name": "{STEM}-archive-tests",')
fixture = f"{ARTIFACT}/📦️packages/🦀️rust/📋️native/🧪️tests/🔣️.json"
count = int(re.search(r'"expectedPackages": (\d+),', read(fixture)).group(1))
replace(fixture, f'"expectedPackages": {count},', f'"expectedPackages": {count + 1},')

owners = "📋️build-owners.json"
later = [found for found in re.finditer(r'    \{\n      "name": "([^"]+)",\n      "root": ', read(owners)) if found.group(1) > NAME]
files[owners] = files[owners][:later[0].start()] + f'    {{\n      "name": "{NAME}",\n      "root": "{SUPPORT}/📦️packages/🦀️rust",\n      "manifest": "{SUPPORT}/📦️packages/🦀️rust/Cargo.toml",\n      "packages": []\n    }},\n' + files[owners][later[0].start():]

laws = read(ARCHIVE)
RULES = [
    (r"artifact_laws::dispatch_original_fixture_command\(&mut (\w+)\.0, (.*?), &meta, (?:policy|MountedOwnerPolicyV1::INTERACTIVE_COMPONENT), &mut identity, \1\.1\.cx\(\)\)\.await", r"\1.dispatch(\2, &meta).await"),
    (r"artifact_laws::settle_registered_typed_operation\(&mut (\w+)\.0, ([\w.]+), (?:policy|MountedOwnerPolicyV1::INTERACTIVE_COMPONENT), &mut identity, \1\.1\.cx\(\)\)\.await", r"\1.settle(\2).await"),
    (r'artifact_laws::dispatch_fixture_action\(&mut (\w+)\.0, ("\w+"), None, &meta, &mut identity, \1\.1\.cx\(\), (?:policy|MountedOwnerPolicyV1::INTERACTIVE_COMPONENT)\.close\)\.await', r"\1.action(\2, &meta).await"),
    (r"artifact_laws::settle_framework_reserved_admission\(&mut (\w+)\.0, (\w+), \1\.1\.cx\(\)\)\.await", r"\1.admitted(\2).await"),
    (r"artifact_laws::admit_document_archive_load\(&mut (\w+)\.0, (\w+), (protocol::DocumentArchivePack \{.*?\}), \1\.1\.cx\(\)\)", r"\1.admit_archive(\2, \3)"),
    (r"artifact_laws::fixture_renew_turn\((\w+)\.1\.cx\(\), artifact_laws::OriginalFixtureCaller::turn_fuel\(\), grant\)", r"\1.renew(grant)"),
    (r"artifact_laws::fixture_renew_turn\((\w+)\.1\.cx\(\), fuel, grant\)", r"\1.renew_with(fuel, grant)"),
    (r"(\w+)\.1\.cx\(\)\.retained_grant\(\)", r"\1.grant()"),
    (r"(\w+)\.0\.advance_typed_operation_publication\(&mut identity, \1\.1\.cx\(\)\)\.await", r"\1.publish().await"),
    (r"PluginApp::maintenance_step\(&mut (\w+)\.0, \1\.1\.cx\(\), [\w:.]+\)", r"\1.maintain()"),
    (r"(\w+)\.0\.maintenance_step\(\1\.1\.cx\(\), [\w:.]+\)", r"\1.maintain()"),
    (r"PluginApp::poll_document_archive_load\(&mut (\w+)\.0, (\w+), &mut identity, \1\.1\.cx\(\)\)\.await", r"\1.poll_archive(\2).await"),
    (r"PluginApp::acknowledge_document_archive_load\(&mut (\w+)\.0, (\w+)\)", r"\1.acknowledge_archive(\2)"),
    (r"PluginApp::typed_operation_diagnostic\(&(\w+)\.0\)", r"\1.diagnostic()"),
    (r'while let Some\(mut page\) = artifact_laws::take_fixture_result_page\(&mut (\w+)\.0, meta\.instance_id, policy\.preparation, \1\.1\.cx\(\)\)\.expect\("presented page"\) \{', r'while let Some((lane, bytes)) = \1.take_result_page(meta.instance_id).expect("presented page") {'),
    (r'\n +artifact_laws::close_fixture_result_page\(&mut page, policy\.close, \w+\.1\.cx\(\)\)\.expect\("page close"\);', ""),
    (r"page\.lane == ", "lane == "),
    (r"page\.bytes\(\)", "&bytes"),
    (r"PluginApp::take_typed_operation_completion\(&mut (\w+)\.0\)\.await", r"\1.take_completion().await"),
    (r'\.expect\("completion"\)\.is_some\(\)', '.expect("completion")'),
    (r"artifact_laws::close_registered_fixture_app\(&mut (\w+)\.0, (?:policy|MountedOwnerPolicyV1::INTERACTIVE_COMPONENT), \1\.1\.cx\(\)\)", r"\1.close()"),
    (r"(\w+)\.1\.cx\(\)\.fuel_remaining\(\)", r"\1.fuel_remaining()"),
    (r", artifact_laws::fixture_identity\(\), ", ", "),
    (r"\(grant, mut identity, mut longest\)", "(grant, mut longest)"),
    (r"\n +let mut identity = artifact_laws::fixture_identity\(\);", ""),
    (r"let \(meta, policy, mut identity\) = \((.*?), artifact_laws::fixture_identity\(\)\);", r"let (meta, policy) = (\1);"),
    (r"let \(meta, mut identity\) = \((.*?), artifact_laws::fixture_identity\(\)\);", r"let meta = \1;"),
    (r"(?m)^use semio_plugin::\{artifact_app_laws as artifact_laws, MountedOwnerPolicyV1, PluginApp\};$", "use semio_plugin::{artifact_app_laws as artifact_laws, MountedOwnerPolicyV1};"),
]
for pattern, replacement in RULES:
    laws = re.sub(pattern, replacement, laws)
left = sorted(set(re.findall(r"\w+\.0\.\w+|&mut \w+\.0\b|&\w+\.0\b|\.1\.cx\(\)|PluginApp::\w+|artifact_laws::(?!meta\b|OriginalFixtureCaller::run_clock)\w+|\bidentity\b(?=\)|,)", laws)))
if left:
    problems.append(f"{ARCHIVE}: still generic: {left}")
files[ARCHIVE] = laws

if problems:
    print("\n".join(problems))
    sys.exit(1)
for path in (listing, fixture, owners):
    json.loads(files[path])
if len(sys.argv) > 1 and sys.argv[1] == "apply":
    for path, body in files.items():
        os.makedirs(os.path.dirname(f"{ROOT}/{path}"), exist_ok=True)
        with open(f"{ROOT}/{path}", "w", encoding="utf-8") as target:
            target.write(body)
    print(f"apply: wrote {len(files)} files")
else:
    print(f"check: every anchor matches, {len(files)} files read or new")
