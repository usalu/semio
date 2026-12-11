from pathlib import Path
cursor=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🚪️io/📝️text/📸️snapshot/🧵️document-cursor/🦀️.rs')
s=cursor.read_text()
def replace(old,new):
 global s
 if old not in s: raise RuntimeError(f'missing expected cursor anchor: {old[:80]}')
 s=s.replace(old,new,1)
replace('enum Phase {\n    Prolog,','enum Phase {\n    TrimStart,\n    TrimEnd,\n    Prolog,')
replace('    pos: usize,\n    phase: Phase,','    pos: usize,\n    trimmed: usize,\n    phase: Phase,')
replace('''        let start = text.len() - text.trim_start().len();
        let end = start + text.trim().len();
        Self { text, start, end, pos: 0, phase: Phase::Prolog, declaration: None, doctype: None, prolog: Vec::new(), open: Vec::new(), root: None }''','''        let end = text.len();
        Self { text, start: 0, end, pos: 0, trimmed: 0, phase: Phase::TrimStart, declaration: None, doctype: None, prolog: Vec::new(), open: Vec::new(), root: None }''')
replace('/// 📏️ Bytes of the trimmed document consumed so far.','/// 📏️ Source bytes scanned or consumed so far.')
replace('''        self.pos
    }

    /// 📐️ Bytes of the trimmed document in total.''','''        self.trimmed + self.pos
    }

    /// 📐️ Source bytes in total.''')
replace('''        self.end - self.start
    }

    /// ➡️''','''        self.text.len()
    }

    /// ➡️''')
replace('        let goal = self.pos.saturating_add(budget.max(1));','        let goal = self.consumed().saturating_add(budget.max(1));')
replace('''                Phase::Done => return Err("XML document cursor already completed".into()),
                Phase::Prolog''','''                Phase::Done => return Err("XML document cursor already completed".into()),
                Phase::TrimStart => self.trim_start_step(),
                Phase::TrimEnd => self.trim_end_step(),
                Phase::Prolog''')
replace('            if self.pos >= goal {','            if self.consumed() >= goal {')
replace('''        self.pos = 0;
        std::mem::take(&mut self.text)''','''        self.pos = 0;
        self.trimmed = 0;
        std::mem::take(&mut self.text)''')
replace('''    fn prolog_step(&mut self) -> Result<(), String> {''','''    fn trim_start_step(&mut self) {
        match self.text[self.start..self.end].chars().next() {
            Some(character) if character.is_whitespace() => { let bytes = character.len_utf8(); self.start += bytes; self.trimmed += bytes; }
            _ => self.phase = Phase::TrimEnd,
        }
    }

    fn trim_end_step(&mut self) {
        match self.text[self.start..self.end].chars().next_back() {
            Some(character) if character.is_whitespace() => { let bytes = character.len_utf8(); self.end -= bytes; self.trimmed += bytes; }
            _ => self.phase = Phase::Prolog,
        }
    }

    fn prolog_step(&mut self) -> Result<(), String> {''')
replace('/// 🌊️ Owns one XML text and parses it resumably: each advance consumes whole tokens until its byte budget is reached, so one turn costs the budget plus at most one token.','/// 🌊️ Owns one XML text and parses it resumably: outer whitespace advances by UTF-8 scalar, while document tokens advance whole.')
cursor.write_text(s)
test=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🚪️io/🧪️tests/🔬️controlled-import/🦀️.rs')
s=test.read_text()
if 'fn xml_cursor_outer_whitespace_is_resumable_and_recoverable()' in s: raise RuntimeError('test already exists')
s+='''
#[test]
fn xml_cursor_outer_whitespace_is_resumable_and_recoverable(){
 let cases:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../📰️xml/🧪️tests/🧫️fixtures/cursor-trim.json")).unwrap();
 for case in cases["cases"].as_array().unwrap(){let repeat=case["repeat"].as_u64().unwrap() as usize;let budget=case["budget"].as_u64().unwrap() as usize;let root=case["root"].as_str();let text=format!("{}{}{}",case["leading"].as_str().unwrap().repeat(repeat),root.map(|name|format!("<{name}/>")).unwrap_or_default(),case["trailing"].as_str().unwrap().repeat(repeat));let mut cancelled=XmlDocumentCursor::new(text.clone());assert_eq!(cancelled.consumed(),0);assert_eq!(cancelled.total(),text.len());for _ in 0..case["cancelAfter"].as_u64().unwrap(){let before=cancelled.consumed();assert!(matches!(cancelled.advance(budget).unwrap(),XmlCursorStep::More));let work=cancelled.consumed()-before;assert!(work>0&&work<=budget+3,"outer trim turn used {work}");}assert!(cancelled.take_partial().is_none());assert_eq!(cancelled.take_text(),text);
  let expected=xml_document_from_text(&text).unwrap();let mut cursor=XmlDocumentCursor::new(text.clone());let outer=(case["leading"].as_str().unwrap().len()+case["trailing"].as_str().unwrap().len())*repeat;while cursor.consumed().saturating_add(budget+3)<outer{let before=cursor.consumed();assert!(matches!(cursor.advance(budget).unwrap(),XmlCursorStep::More));let work=cursor.consumed()-before;assert!(work>0&&work<=budget+3,"outer trim turn used {work}");}let document=loop{match cursor.advance(budget).unwrap(){XmlCursorStep::More=>{},XmlCursorStep::Complete(document)=>break document}};assert_eq!(document,expected);assert_eq!(cursor.consumed(),text.len());let mut reader=quick_xml::Reader::from_str(text.trim());let mut name=None;loop{match reader.read_event().unwrap(){quick_xml::events::Event::Empty(element)|quick_xml::events::Event::Start(element)=>{name=Some(String::from_utf8(element.name().as_ref().to_vec()).unwrap());break;},quick_xml::events::Event::Eof=>break,_=>{}}}assert_eq!(name.as_deref(),root);
 }
}
'''
test.write_text(s)
