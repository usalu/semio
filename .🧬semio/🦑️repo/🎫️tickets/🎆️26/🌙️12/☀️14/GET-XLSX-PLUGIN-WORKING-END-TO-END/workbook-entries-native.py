from pathlib import Path
import subprocess,json
ticket=Path(__file__).parent
p=ticket/'sheet-inert-owner-probe.py';s=p.read_text();scope={'__file__':str(p)};exec(s[:s.index("tests=r'''")],scope)
pre=scope['preamble'].replace('["urn:r1","urn:r2"]','["http://schemas.openxmlformats.org/officeDocument/2006/relationships","http://purl.oclc.org/ooxml/officeDocument/relationships"]').replace('pub use crate::{WorksheetCellCursor,WorksheetCellPosition,WorksheetCellStatus};','').replace('MaterializedRevisionView,XmlNode','XmlNode');nested=scope['scope'];base=scope['base'];names=nested['names'];attribute=nested['attribute'];selection=base/'🧬️schema/📘️workbook-selection'
entries=(selection/'workbook-entries.rs').read_text();laws=(selection/'🧪️tests/🔬️discovery/🦀️.rs').read_text().split('\n',1)[1].replace('include_str!("sheets.tsv")',json.dumps((selection/'🧪️tests/🔬️discovery/sheets.tsv').read_text(),ensure_ascii=False))
pre=pre.replace('#[derive(Debug)]pub struct Attr','#[derive(Debug,Clone,Default)]pub struct Attr').replace('#[derive(Debug)]pub enum XmlNode','#[derive(Debug,Clone)]pub enum XmlNode')
pre+='\nextern crate self as semio_s_artifact_stdio_xlsx_base_vocabulary;extern crate self as semio_s_artifact_stdio_xml;pub mod schema{pub mod snapshot{pub use crate::XmlNode;}}pub mod revision{pub use crate::XmlNode;}\n'
text='\n'.join([pre,names,attribute,'mod workbook_entries{'+entries+'}','mod discovery_laws{'+laws+'}']);out=ticket/'🗑️generated/workbook-entries-native';r=subprocess.run(['rustc','--crate-name','workbook_entries','--edition','2021','--test','-','-o',str(out)],input=text,text=True,capture_output=True)
if r.returncode:print(r.stderr);raise SystemExit(r.returncode)
r=subprocess.run([str(out)],text=True,capture_output=True);print(r.stdout);print(r.stderr);raise SystemExit(r.returncode)
