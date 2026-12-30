import fs from "node:fs";

const path = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🔗️graph-source/🦀️.rs";
const source = fs.readFileSync(path, "utf8");
const start = source.indexOf("    fn record_role(", source.indexOf("impl ObjectSource for GraphSource"));
const end = source.indexOf("    fn record_role_dependencies(", start);
if (start < 0 || end <= start || !source.slice(start, end).includes("value: role.clone()")) throw Error("Graph role custody anchor changed");
const replacement = [
    "    fn record_role(&mut self, value: &PdfObject, role: PdfStreamRoleValue) {",
    "        let mut identities = self.identities_of(value);",
    "        let Some(last) = identities.pop() else { return };",
    "        let mut store = |identity: PdfGraphIdentity, role: PdfStreamRoleValue| {",
    "            let dependencies = self.generators_of(&identity);",
    "            if let Some(current) = self.admitted_roles.iter_mut().find(|current| current.identity == identity && current.value.kind() == role.kind()) {",
    "                current.value = role;",
    "                current.dependencies = dependencies;",
    "            } else {",
    "                self.admitted_roles.push(PdfAdmittedStreamRole { dependencies, identity, value: role });",
    "            }",
    "        };",
    "        for identity in identities {",
    "            store(identity, role.clone());",
    "        }",
    "        store(last, role);",
    "    }",
    "",
].join("\n");
if (process.argv.includes("--apply")) fs.writeFileSync(path, source.slice(0, start) + replacement + source.slice(end));
else fs.writeFileSync(new URL("🗑️generated/pdf-role-transfer-stage.rs", import.meta.url),
    replacement + "    fn record_role_dependencies(");
