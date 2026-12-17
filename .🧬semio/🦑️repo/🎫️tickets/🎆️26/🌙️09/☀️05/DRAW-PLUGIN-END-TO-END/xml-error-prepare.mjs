import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
const ticket=dirname(fileURLToPath(import.meta.url));
const root=process.cwd();
const target="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🚪️io/📝️text/📸️snapshot/🧵️document-cursor/🦀️.rs";
const generated=join(ticket,'🗑️generated');await mkdir(generated,{recursive:true});
let source=await readFile(join(root,target),'utf8');
const pairs=[
["use crate::schema::snapshot::{validate_xml_document_boundaries, XmlAttr, XmlDeclaration, XmlDoctype, XmlDocument, XmlNode};","use crate::schema::snapshot::{validate_xml_boundary_parts, XmlAttr, XmlDeclaration, XmlDoctype, XmlDocument, XmlNode};"],
[`        let document = XmlDocument { root: self.root.take(), doctype: self.doctype.take(), declaration: self.declaration.take(), prolog: std::mem::take(&mut self.prolog), epilog: std::mem::take(&mut self.epilog) };
        validate_xml_document_boundaries(&document)?;`,
`        validate_xml_boundary_parts(self.declaration.as_ref(), &self.prolog, self.doctype.as_ref(), &self.epilog)?;
        let document = XmlDocument { root: self.root.take(), doctype: self.doctype.take(), declaration: self.declaration.take(), prolog: std::mem::take(&mut self.prolog), epilog: std::mem::take(&mut self.epilog) };`],
[`            let OpenElement { name, attrs, children } = self.open.pop().expect("open element checked above");
            if close != name {
                return Err(format!("closing tag mismatch: expected </{}>, got </{}>", name, close));
            }`,
`            if close != parent.name {
                return Err(format!("closing tag mismatch: expected </{}>, got </{}>", parent.name, close));
            }
            let OpenElement { name, attrs, children } = self.open.pop().expect("open element checked above");`]
];
if(process.argv.includes('--fixed'))for(const [oldText,newText] of pairs){if(source.split(oldText).length!==2)throw Error('cursor source no longer matches candidate patch');source=source.replace(oldText,newText);}
const tests=(await readFile(join(ticket,'xml-error-ownership-tests.rs'),'utf8')).replace('"__FIXTURE_PATH__"',JSON.stringify(resolve(ticket,'xml-error-ownership-cases.txt')));
const overlay=join(generated,'xml-error-cursor.rs');
await writeFile(overlay,source+'\n'+await readFile(join(ticket,'xml-retire-transfer-candidate.rs'),'utf8')+'\n'+tests);
const harness=(await readFile(join(ticket,'xml-retire-transfer-harness.rs'),'utf8')).replace('"__OVERLAY_PATH__"',JSON.stringify(resolve(overlay)));
await writeFile(join(generated,'xml-error-harness.rs'),harness);
