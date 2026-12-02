import json
from pathlib import Path

ticket = Path(__file__).parent
schema = Path.cwd() / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema'
source = (schema / '🧬️mutations/🧭️canonical-edit/🦀️.rs').read_text()
fields = source[source.index('fn validate_array_creation_fields'):source.index('/// 🧮️ Retains vacancy validation')]
preview = source[source.index('pub struct ArrayCreationPreview'):source.index('    /// 📦️ Quotes or admits overlap storage')]
vacancy = (schema / '💡️inferences/🧭️cell-address/🧮️array-groups/🕳️vacancy/🦀️.rs').read_text()
bounds = vacancy[vacancy.index('pub fn validate_array_creation_bounds'):vacancy.index('/// 🛡️ Checks merge')]
content = schema / '🗣️vocabulary/🧮️formula/🔎️content/🦀️.rs'
cases = json.loads((ticket / 'xlsx-formula-content-cases.json').read_text())
cases_rust = ','.join(f'({json.dumps(c["formula"], ensure_ascii=False)}, {str(c["content"]).lower()})' for c in cases)
out = ticket / '🗑️generated/xlsx-retained-formula.rs'
out.write_text(f'''#![allow(dead_code, private_interfaces)]
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
pub mod standards {{ pub mod v_ecma_376 {{ pub mod subsets {{ pub mod base {{ pub mod schema {{ pub mod vocabulary {{ pub mod formula {{
 #[path="{content}"] pub mod content;
}} }} }} }} }} }} }}
use std::sync::Arc;
use standards::v_ecma_376::subsets::base::schema::vocabulary::formula::content::{{has_formula_content, FormulaContentCursor}};
#[derive(Clone)] struct XmlPart {{ document: Document }}
#[derive(Clone)] struct Document {{ root: Option<()> }}
#[derive(Clone)] struct XlsxSnapshot {{ xml_parts: Vec<XmlPart> }}
mod cell_address {{
 use super::XlsxSnapshot;
 pub const XLSX_MAX_ROW: u32 = 1_048_576; pub const XLSX_MAX_COLUMN: u32 = 16_383;
 #[derive(Clone)] pub struct Worksheet;
 pub struct XlsxWorksheetAuthority;
 impl XlsxWorksheetAuthority {{ pub fn into_parts(self, _: &XlsxSnapshot) -> Result<(Worksheet,usize),String> {{ Ok((Worksheet,0)) }} }}
 pub struct Resolved {{ pub part_index: usize }}
 pub fn resolve_xlsx_worksheet_address(_: &XlsxSnapshot, _: &Worksheet) -> Result<Resolved,String> {{ Ok(Resolved {{ part_index: 0 }}) }}
}}
mod create_array_formula {{
 use super::cell_address::Worksheet;
 #[derive(Clone)] pub struct CreateArrayFormula {{ pub worksheet: Worksheet, pub first_row: u32, pub first_col: u32, pub last_row: u32, pub last_col: u32, pub formula: String }}
}}
type Rectangle = (u32,u32,u32,u32);
use cell_address::{{XLSX_MAX_ROW, XLSX_MAX_COLUMN}};
{bounds}
#[derive(Debug,PartialEq,Eq)] enum ArrayGroupStatus {{ Progress, NeedBudget(usize), Complete }}
struct ArrayCreationVacancyCursor;
impl ArrayCreationVacancyCursor {{
 fn new(_: (u32,u32,u32,u32)) -> Self {{ Self }}
 fn is_complete(&self) -> bool {{ false }}
 fn advance(&mut self, _: &(), _: usize) -> Result<(usize,ArrayGroupStatus),String> {{ Ok((1,ArrayGroupStatus::Complete)) }}
}}
fn array_creation_worksheet(_: &XlsxSnapshot, creation: &create_array_formula::CreateArrayFormula) -> Result<cell_address::Resolved,String> {{ validate_array_creation_fields(creation)?; Ok(cell_address::Resolved {{ part_index: 0 }}) }}
{fields}
{preview}
}}
fn make(formula: &str) -> ArrayCreation {{ ArrayCreation {{ worksheet: cell_address::Worksheet, first_row: 2, first_col: 1, last_row: 2, last_col: 1, formula: formula.into() }} }}
fn main() {{
 let snapshot = Arc::new(XlsxSnapshot {{ xml_parts: vec![XmlPart {{ document: Document {{ root: Some(()) }} }}] }});
 let mut zero = ArrayCreationPreview::new(snapshot.clone(), make(" 1")).unwrap();
 assert_eq!(zero.advance(0).unwrap(), (0, ArrayGroupStatus::NeedBudget(1)));
 let mut empty = ArrayCreationPreview::new(snapshot.clone(), make("")).unwrap();
 assert_eq!(empty.advance(0).unwrap_err(), "invalid array formula or rectangle");
 let mut bad = make("1"); bad.first_row = 0;
 assert!(ArrayCreationPreview::new(snapshot.clone(), bad).is_err());
 let mut authority = ArrayCreationPreview::from_worksheet(snapshot.clone(), cell_address::XlsxWorksheetAuthority, (2,1,2,1), format!("{{}}1", " ".repeat(64))).unwrap();
 for _ in 0..64 {{ assert_eq!(authority.advance(1).unwrap(), (1, ArrayGroupStatus::Progress)); }}
 assert!(ArrayCreationPreview::from_worksheet(snapshot.clone(), cell_address::XlsxWorksheetAuthority, (0,1,2,1), "1".into()).is_err());
 let mut long = ArrayCreationPreview::new(snapshot.clone(), make(&format!("{{}}1", " ".repeat(4096)))).unwrap();
 for _ in 0..4096 {{ assert_eq!(long.advance(1).unwrap(), (1, ArrayGroupStatus::Progress)); }}
 for (formula, valid) in [{cases_rust}] {{
  let mut preview = ArrayCreationPreview::new(snapshot.clone(), make(formula)).unwrap();
  let result = loop {{ match preview.advance(1) {{ Err(error) => break Err(error), Ok((work, ArrayGroupStatus::Complete)) => {{ assert!(work <= 1); break Ok(()); }}, Ok((work,_)) => assert!(work <= 1) }} }};
  assert_eq!(result.is_ok(), valid); if let Err(error) = result {{ assert_eq!(error, "invalid array formula or rectangle"); }}
 }}
 println!("retained formula validation matched the neutral corpus");
}}
''')
