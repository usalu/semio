import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const base = path.dirname(fileURLToPath(import.meta.url));
const source = path.join(process.cwd(), '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🌿️xml-edits/🦀️.rs');
const text = fs.readFileSync(source, 'utf8').replace('//! 🌿️ Sparse XML tree removals and replacements.', '').replace('use semio_s_artifact_stdio_xml::schema::{diff::{XmlChildModified, XmlChildrenDiff, XmlElementDiff, XmlNodeDiff}, snapshot::XmlNode};', 'use super::{XmlChildModified, XmlChildrenDiff, XmlElementDiff, XmlNodeDiff, XmlNode};').replace('use semio_s_artifact_stdio_xml::schema::diff::XmlChildAdded;', 'use super::super::XmlChildAdded;');
fs.mkdirSync(path.join(base, '🗑️generated'), { recursive: true });
fs.writeFileSync(path.join(base, '🗑️generated/patch.rs'), fs.readFileSync(path.join(base, 'xlsx-patch-harness-input.rs'), 'utf8').replace('/* SOURCE */', text));
