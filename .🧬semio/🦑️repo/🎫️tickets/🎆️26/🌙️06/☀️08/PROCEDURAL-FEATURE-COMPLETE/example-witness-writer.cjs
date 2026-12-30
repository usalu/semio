const fs=require('fs');
const actor='🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/📬️typed-operation/🦀️.rs';
const base='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/';
const mounted=base+'🧵️retained-command/🔄️full-operation/📃️mounted/🦀️.rs';
const unit=base+'🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs';
const edits=new Map();
function replace(p,a,b){let s=edits.get(p)??fs.readFileSync(p,'utf8');if(s.split(a).length!==2)throw Error('expected exactly one match: '+p+' '+a.slice(0,100));edits.set(p,s.replace(a,b));}
const codec=`/// 🧾️ Closed document-effect custody of a successful typed operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypedOperationDocumentPublication { None, One { sequence:u32, attempt:u8 }, Multiple }
impl TypedOperationDocumentPublication {
    pub const MAGIC: &'static [u8] = b"\\xffsemio.typed-operation-success.v1\\0";
    pub const MAX_BYTES: usize = Self::MAGIC.len()+6;
    /// 📦️ Encodes a bounded success witness; non-success terminal bodies remain unchanged.
    pub fn encode(self)->([u8;Self::MAX_BYTES],usize){let mut bytes=[0;Self::MAX_BYTES];let n=Self::MAGIC.len();bytes[..n].copy_from_slice(Self::MAGIC);match self{Self::None=>{bytes[n]=0;(bytes,n+1)},Self::One{sequence,attempt}=>{bytes[n]=1;bytes[n+1..n+5].copy_from_slice(&sequence.to_le_bytes());bytes[n+5]=attempt;(bytes,n+6)},Self::Multiple=>{bytes[n]=2;(bytes,n+1)}}}
    /// 🔍️ Accepts only canonical successful bodies, rejecting malformed or foreign values.
    pub fn decode(bytes:&[u8])->Option<Self>{let body=bytes.strip_prefix(Self::MAGIC)?;match body{[0]=>Some(Self::None),[1,a,b,c,d,attempt]=>Some(Self::One{sequence:u32::from_le_bytes([*a,*b,*c,*d]),attempt:*attempt}),[2]=>Some(Self::Multiple),_=>None}}
    /// ➕️ Records only a load accepted by the operation-owned effect outbox.
    pub fn handed_off(self,sequence:u32,attempt:u8)->Self{match self{Self::None=>Self::One{sequence,attempt},_=>Self::Multiple}}
}

`;
replace(actor,'/// 🛤️ A closed actor result vocabulary defines every publication lane.',codec+'/// 🛤️ A closed actor result vocabulary defines every publication lane.');
replace(mounted,'pub effect_handed_off:bool,pub witness_requested:bool','pub effect_handed_off:bool,pub document_publication:semio_framework_actor::typed_operation_page::TypedOperationDocumentPublication,pub witness_requested:bool');
replace(mounted,'effect_handed_off:false,witness_requested:commit_witness','effect_handed_off:false,document_publication:semio_framework_actor::typed_operation_page::TypedOperationDocumentPublication::None,witness_requested:commit_witness');
replace(mounted,'  let source=match plan.intent{','  let (success_bytes,success_len)=self.page_publication.document_publication.encode();\n  let source=match plan.intent{');
replace(mounted,'PublicationRawReason::Complete=>b"typed-operation-complete"','PublicationRawReason::Complete=>&success_bytes[..success_len]');
replace(unit,'+2*std::mem::size_of::<bool>()+origin_bytes,capacity_bytes:if typed_load','+2*std::mem::size_of::<bool>()+std::mem::size_of::<semio_framework_actor::typed_operation_page::TypedOperationDocumentPublication>()+origin_bytes,capacity_bytes:if typed_load');
replace(unit,'                        let retained=match &effect{Effect::LoadOperationDocument','                        let handed_off_document=matches!(&effect,Effect::LoadOperationDocument{..});\n                        let retained=match &effect{Effect::LoadOperationDocument');
replace(unit,'                        mounted.page_publication.effect_handed_off=true;mounted.progress_pending=true;\n                        mounted.page_publication.plan=Some(PublicationPagePlan{token,intent:PublicationPageIntent::Accepted{lane:TypedOperationResultLane::Effect,count:self.tools.typed_effect_outbox.len()as u64}});','                        if handed_off_document{mounted.page_publication.document_publication=mounted.page_publication.document_publication.handed_off(token.sequence,token.attempt);}\n                        mounted.page_publication.effect_handed_off=true;mounted.progress_pending=true;\n                        mounted.page_publication.plan=Some(PublicationPagePlan{token,intent:PublicationPageIntent::Accepted{lane:TypedOperationResultLane::Effect,count:self.tools.typed_effect_outbox.len()as u64}});');
const dir='🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/📬️typed-operation/🧪️tests';
const magic=Buffer.from('\xffsemio.typed-operation-success.v1\0','latin1');
const fixtures={none:Buffer.concat([magic,Buffer.from([0])]),one:Buffer.concat([magic,Buffer.from([1,3,0,0,0,1])]),multiple:Buffer.concat([magic,Buffer.from([2])])};
const schema={version:1,lane:10,success:{prefixHex:"ff73656d696f2e74797065642d6f7065726174696f6e2d737563636573732e763100",variants:[{tag:0,name:"none",bytes:0},{tag:1,name:"one",bytes:5,fields:[{name:"sequence",type:"u32le"},{name:"attempt",type:"u8"}]},{tag:2,name:"multiple",bytes:0}]},nonSuccess:"Existing UTF-8 or empty terminal body"};
let a=edits.get(actor);a+=`\n#[cfg(test)]\nmod document_publication_fixture {\n    use super::TypedOperationDocumentPublication as Document;\n    #[test]\n    fn binary_success_fixtures_are_closed_and_disjoint_from_utf8_outcomes(){\n        let cases=[(Document::None,include_bytes!("🧪️tests/none.bin").as_slice()),(Document::One{sequence:3,attempt:1},include_bytes!("🧪️tests/one.bin").as_slice()),(Document::Multiple,include_bytes!("🧪️tests/multiple.bin").as_slice())];\n        for (value,fixture) in cases{let (bytes,len)=value.encode();assert_eq!(&bytes[..len],fixture);assert_eq!(Document::decode(fixture),Some(value));assert!(std::str::from_utf8(fixture).is_err());}\n        assert_eq!(Document::decode(b""),None);assert_eq!(Document::decode(b"typed-operation-complete"),None);assert_eq!(Document::decode(b"cancelled"),None);\n        let (mut bytes,len)=Document::One{sequence:3,attempt:1}.encode();assert_eq!(Document::decode(&bytes[..len-1]),None);bytes[Document::MAGIC.len()]=3;assert_eq!(Document::decode(&bytes[..len]),None);\n        assert_eq!(Document::None.handed_off(3,1).handed_off(4,0),Document::Multiple);\n    }\n}\n`;edits.set(actor,a);
if(!process.argv.includes("--check"))for(const [p,s] of edits)fs.writeFileSync(p,s);
if(!process.argv.includes("--check")){for(const [name,bytes] of Object.entries(fixtures))fs.writeFileSync(dir+'/'+name+'.bin',bytes);fs.writeFileSync(dir+'/document-publication.json',JSON.stringify(schema,null,2)+'\n');}
console.log([...edits.keys(),...Object.keys(fixtures).map(n=>dir+'/'+n+'.bin'),dir+'/document-publication.json'].join('\n'));

if(process.argv.includes("--check")){(async()=>{const Parser=require("web-tree-sitter");await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(require.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm")));for(const [p,s] of edits)if(p.endsWith(".rs")){const tree=parser.parse(s);if(tree.rootNode.hasError())throw Error("Rust syntax error: "+p);console.log("Rust syntax OK "+p)}})().catch(e=>{console.error(e);process.exitCode=1})}
