//! 🧭️ Bounded, provisional selection over an already resolved original comment-part projection.
//! This draft does not issue Store authority and must not be used to authorize writes.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Cell { pub row: u32, pub column: u32 }

#[derive(Clone, Copy)]
pub struct Person<'a> { pub id: &'a str }

#[derive(Clone, Copy)]
pub struct Message<'a> {
    pub node_index: usize,
    pub id: &'a str,
    pub parent: Option<&'a str>,
    pub person: &'a str,
    pub cell: Option<Cell>,
    pub resolved: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Target {
    pub root_index: usize,
    pub root_id: [u8; 16],
    pub person_id: [u8; 16],
    pub cell: Cell,
    pub resolved: bool,
    pub base_revision: [u8; 32],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome { Target(Target), Absent, Invalid, Stale }

fn guid(input: &str) -> Option<[u8; 16]> {
    let b = input.as_bytes();
    if b.len() != 38 || b[0] != b'{' || b[37] != b'}' { return None }
    let mut out = [0; 16];
    let mut offset = 0;
    let mut high = None;
    for (index, &byte) in b[1..37].iter().enumerate() {
        if matches!(index, 8 | 13 | 18 | 23) {
            if byte != b'-' { return None }
            continue;
        }
        let digit = match byte { b'0'..=b'9' => byte - b'0', b'a'..=b'f' => byte - b'a' + 10, b'A'..=b'F' => byte - b'A' + 10, _ => return None };
        if let Some(first) = high.take() {
            if offset == out.len() { return None }
            out[offset] = first << 4 | digit;
            offset += 1;
        } else { high = Some(digit); }
    }
    (offset == 16 && high.is_none()).then_some(out)
}

/// 🧮️ Each consumed unit performs at most one GUID parse or one record comparison.
pub struct Cursor<'a> {
    people: &'a [Person<'a>],
    messages: &'a [Message<'a>],
    cell: Cell,
    revision: [u8; 32],
    phase: u8,
    outer: usize,
    inner: usize,
    match_count: usize,
    selected: Option<usize>,
    output: Option<Outcome>,
}

impl<'a> Cursor<'a> {
    pub fn new(people: &'a [Person<'a>], messages: &'a [Message<'a>], cell: Cell, revision: [u8; 32]) -> Self {
        let invalid = people.len() > 256 || messages.len() > 256 || cell.row == 0 || cell.row > 1_048_576 || cell.column > 16_383;
        Self { people, messages, cell, revision, phase: 0, outer: 0, inner: 0, match_count: 0, selected: None, output: invalid.then_some(Outcome::Invalid) }
    }

    pub fn advance(&mut self, current_revision: &[u8; 32], fuel: usize) -> (usize, Option<Outcome>) {
        if *current_revision != self.revision { self.output = Some(Outcome::Stale); return (0, self.output) }
        if self.output.is_some() { return (0, self.output) }
        let mut work = 0;
        while work < fuel && self.output.is_none() {
            work += 1;
            match self.phase {
                0 => {
                    if self.outer == self.people.len() { self.phase = 1; self.outer = 0; self.inner = 0; continue }
                    let Some(id) = guid(self.people[self.outer].id) else { self.output = Some(Outcome::Invalid); continue };
                    if self.inner == self.outer { self.outer += 1; self.inner = 0; continue }
                    if guid(self.people[self.inner].id) == Some(id) { self.output = Some(Outcome::Invalid) } else { self.inner += 1 }
                }
                1 => {
                    if self.outer == self.messages.len() { self.phase = 2; self.outer = 0; self.inner = 0; continue }
                    let item = self.messages[self.outer];
                    let Some(id) = guid(item.id) else { self.output = Some(Outcome::Invalid); continue };
                    if item.node_index > 255 || (self.outer > 0 && self.messages[self.outer - 1].node_index >= item.node_index) ||
                        guid(item.person).is_none() || item.parent.is_some_and(|p| guid(p).is_none()) ||
                        item.cell.is_some_and(|p| p.row == 0 || p.row > 1_048_576 || p.column > 16_383) {
                        self.output = Some(Outcome::Invalid); continue
                    }
                    if self.inner == self.outer { self.outer += 1; self.inner = 0; continue }
                    let prior = self.messages[self.inner];
                    if guid(prior.id) == Some(id) || (prior.parent.is_none() && item.parent.is_none() && prior.cell.is_some() && prior.cell == item.cell) {
                        self.output = Some(Outcome::Invalid)
                    } else { self.inner += 1 }
                }
                2 => {
                    if self.outer == self.messages.len() { self.phase = 3; self.outer = 0; self.inner = 0; continue }
                    if self.inner == self.people.len() {
                        if self.match_count != 1 { self.output = Some(Outcome::Invalid); continue }
                        self.outer += 1; self.inner = 0; self.match_count = 0; continue
                    }
                    if guid(self.messages[self.outer].person) == guid(self.people[self.inner].id) { self.match_count += 1 }
                    self.inner += 1;
                }
                3 => {
                    if self.outer == self.messages.len() {
                        let outcome = match self.selected {
                            None => Outcome::Absent,
                            Some(index) => {
                                let row = self.messages[index];
                                Outcome::Target(Target { root_index: row.node_index, root_id: guid(row.id).expect("validated GUID"), person_id: guid(row.person).expect("validated GUID"), cell: self.cell, resolved: row.resolved, base_revision: self.revision })
                            }
                        };
                        self.output = Some(outcome); continue
                    }
                    let row = self.messages[self.outer];
                    if let Some(parent) = row.parent {
                        if self.inner == self.messages.len() {
                            if self.match_count != 1 { self.output = Some(Outcome::Invalid); continue }
                            self.outer += 1; self.inner = 0; self.match_count = 0; continue
                        }
                        let candidate = self.messages[self.inner];
                        if candidate.parent.is_none() && guid(candidate.id) == guid(parent) &&
                            candidate.cell.is_some() && (row.cell.is_none() || row.cell == candidate.cell) { self.match_count += 1 }
                        self.inner += 1;
                    } else {
                        if row.cell.is_none() { self.output = Some(Outcome::Invalid); continue }
                        if row.cell == Some(self.cell) {
                            if self.selected.is_some() { self.output = Some(Outcome::Invalid); continue }
                            self.selected = Some(self.outer);
                        }
                        self.outer += 1;
                    }
                }
                _ => self.output = Some(Outcome::Invalid),
            }
        }
        (work, self.output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const A: &str = "{00000000-0000-0000-0000-0000000000A1}";
    const B: &str = "{00000000-0000-0000-0000-0000000000B2}";
    const ROOT: &str = "{00000000-0000-0000-0000-000000000001}";
    const REPLY: &str = "{00000000-0000-0000-0000-000000000002}";
    #[test]
    fn bounded_target_refusal_and_staleness() {
        let people = [Person{id:A}, Person{id:B}];
        let messages = [Message{node_index:0,id:ROOT,parent:None,person:A,cell:Some(Cell{row:1,column:0}),resolved:false},
            Message{node_index:1,id:REPLY,parent:Some(ROOT),person:B,cell:None,resolved:false}];
        let rev = [7;32];
        let mut cursor = Cursor::new(&people,&messages,Cell{row:1,column:0},rev);
        assert_eq!(cursor.advance(&rev,0),(0,None));
        let result = loop { let (work,result) = cursor.advance(&rev,1); assert!(work <= 1); if let Some(result)=result { break result } };
        assert!(matches!(result,Outcome::Target(Target{root_index:0,..})));
        assert_eq!(cursor.advance(&[8;32],1),(0,Some(Outcome::Stale)));
        let mut stale = Cursor::new(&people,&messages,Cell{row:1,column:0},rev);
        assert_eq!(stale.advance(&[8;32],1),(0,Some(Outcome::Stale)));
        let dup = [people[0],people[0]];
        let mut bad = Cursor::new(&dup,&messages,Cell{row:1,column:0},rev);
        assert_eq!(bad.advance(&rev,100).1,Some(Outcome::Invalid));
    }
    #[test]
    fn original_neutral_cases_match_selection_outcomes() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("xlsx-thread-target-cases.json")).unwrap();
        const THIRD: &str = "{00000000-0000-0000-0000-000000000003}";
        const UNKNOWN: &str = "{00000000-0000-0000-0000-000000000099}";
        for case in cases["cases"].as_array().unwrap() {
            let change = case["change"].as_str().unwrap();
            if matches!(change, "external-thread-target" | "duplicate-thread-relationship") { continue }
            let mut people = vec![Person { id: A }, Person { id: B }];
            let mut rows = vec![Message { node_index:0,id:ROOT,parent:None,person:A,cell:Some(Cell{row:1,column:0}),resolved:false },
                Message { node_index:1,id:REPLY,parent:Some(ROOT),person:B,cell:Some(Cell{row:1,column:0}),resolved:false }];
            match change {
                "duplicate-root-id" => rows.push(Message{node_index:2,..rows[0]}),
                "duplicate-root-ref" => rows.push(Message{node_index:2,id:THIRD,..rows[0]}),
                "duplicate-person-id" => people.push(people[0]),
                "unknown-person-id" => rows[0].person=UNKNOWN,
                "malformed-root-id" => rows[0].id="{bad}",
                "malformed-person-id" => rows[0].person="{bad}",
                "orphan-reply" => rows[1].parent=Some(UNKNOWN),
                "contradictory-reply-ref" => rows[1].cell=Some(Cell{row:1,column:2}),
                "oversized-records" => while rows.len()<=256 { rows.push(rows[0]); },
                _ => {}
            }
            let col = if case["selection"] == "B1" { 1 } else { 0 };
            let rev=[7;32];let current=if change=="stale-revision" {[8;32]} else {rev};
            let mut cursor=Cursor::new(&people,&rows,Cell{row:1,column:col},rev);
            let mut result=None;for _ in 0..300_000 { let (work,value)=cursor.advance(&current,1);assert!(work<=1);if value.is_some(){result=value;break} }
            let outcome=match result.expect("bounded completion") {Outcome::Target(_) => "target", Outcome::Absent => "absent", Outcome::Invalid | Outcome::Stale => "refused"};
            assert_eq!(outcome,case["outcome"].as_str().unwrap(),"{}",case["id"]);
        }
    }

}
