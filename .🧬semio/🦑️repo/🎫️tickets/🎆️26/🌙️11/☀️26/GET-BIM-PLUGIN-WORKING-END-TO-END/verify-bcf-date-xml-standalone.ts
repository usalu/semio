import {createHash} from "node:crypto";
import {mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";

const [stage,inventorySha]=process.argv.slice(2);
if (!stage || !/^[a-z][a-z0-9-]*$/.test(stage) || !/^[0-9a-f]{64}$/.test(inventorySha??"")) throw Error("expected a pinned source stage");
const generated=join(import.meta.dir,"🗑️generated"),root=join(generated,stage);
const digest=(bytes:Buffer)=>createHash("sha256").update(bytes).digest("hex");
const manifest=readFileSync(join(root,"inventory.json"));
if (digest(manifest)!==inventorySha) throw Error("inventory changed");
const inventory=new Map<string,string>(JSON.parse(manifest.toString()).map(([path,,post]:string[])=>[path,post]));
function read(path:string):string {
  const bytes=readFileSync(join(root,"tree",path));
  if (digest(bytes)!==inventory.get(path)) throw Error("staged source changed: "+path);
  return bytes.toString("utf8");
}

const bim="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any";
const xml="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🚪️io/📝️text/📸️snapshot/🦀️.rs";
function between(text:string,left:string,right:string,after=0):string {
  const at=text.indexOf(left,after),end=text.indexOf(right,at+left.length);
  if (at<0 || end<=at) throw Error("source boundary changed: "+left);
  return text.slice(at,end);
}

const fixture=join(dirname(xml),"🧵️escape/🧫️cases.tsv");
read(fixture);
const dateVectors=bim+"/✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/📅️bcf-date-vectors.tsv";
read(dateVectors);
const xmlBlock=between(read(xml),"fn xml_escape_piece(","pub fn xml_document_to_text(");
const literal='include_str!("🧵️escape/🧫️cases.tsv")';
if (xmlBlock.split(literal).length!==2) throw Error("XML fixture include changed");
const warm=between(read(bim+"/🚪️io/💬️bcf/🦀️.rs"),"pub fn date_time(","fn unit(");
const issued=read(bim+"/🚪️io/📤️export/🏗️ifc/🦀️.rs");
const prepare=issued.indexOf("pub fn prepare(",issued.indexOf("impl OriginalBcfCreationDate"));
const scanner=between(issued,"        if self.phase == 0 {\n            if let Some(&byte)", "        self.pending = match self.phase",prepare);
const suffix=between(issued,'match self.zone { 1 => b"T00:00:00+00:00"',"; if suffix.is_empty()");
const tests=`
#[derive(Default)]
struct Scanner {scan: usize, seen_t: bool, plus: bool, last: u8, offset: Option<usize>, colon: bool, dot: bool, zone: u8, phase: u8}
impl Scanner {
    fn step(&mut self,text:&str)->Result<Option<u8>,()> {
${scanner}
        Ok(None)
    }
    fn normalized(text:&str)->String {
        let mut state=Self::default();
        for _ in 0..=text.len() { state.step(text).unwrap(); }
        assert_eq!(state.phase,1);
        let suffix:&[u8]=${suffix};
        format!("{text}{}",std::str::from_utf8(suffix).unwrap())
    }
}
#[test]
fn actual_issued_zone_scan_matches_warm_formatter_and_neutral_inputs() {
    for case in include_str!(${JSON.stringify(join(root,"tree",dateVectors))}).lines() {
        let (input,expected)=case.split_once('|').unwrap();
        assert_eq!(date_time(input),expected);
        assert_eq!(Scanner::normalized(input),expected);
    }
    for input in ["", "T", "2000-01-02T03:04:05.001-09:00", "2000-01-02T03:04:05-0900", "éT12:23-ü:00", "éT12:23-::...","+T"] {
        assert_eq!(Scanner::normalized(input),date_time(input));
    }
}
#[test]
fn staged_xml_rejects_equal_length_foreign_text_without_consuming_the_pending_byte() {
    let source=String::from("&é");
    let foreign=source.clone();
    let mut cursor=XmlEscapeCursor::new(&source,false,true);
    assert!(cursor.check_pending(&source).is_err());
    assert_eq!(cursor.prepare(&source).unwrap(),XmlEscapeTurn::Byte(b'&'));
    assert!(cursor.check_source(&foreign).is_err());
    assert!(cursor.check_pending(&foreign).is_err());
    assert!(cursor.commit(&foreign).is_err());
    assert_eq!(cursor.prepare(&source).unwrap(),XmlEscapeTurn::Byte(b'&'));
    cursor.check_pending(&source).unwrap();
    cursor.commit(&source).unwrap();
    assert_eq!(cursor.prepare(&source).unwrap(),XmlEscapeTurn::Byte(b'a'));
}
`;
const out=join(generated,"part21-values-standalone","bcf-date-xml.rs");
mkdirSync(dirname(out),{recursive:true});
writeFileSync(out,xmlBlock.replace(literal,`include_str!(${JSON.stringify(join(root,"tree",fixture))})`)+warm+tests);
console.log(out);
