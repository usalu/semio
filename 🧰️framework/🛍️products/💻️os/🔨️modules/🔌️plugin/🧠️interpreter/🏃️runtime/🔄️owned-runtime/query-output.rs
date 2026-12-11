//! 🧾️ Collects an original query result only through the guest's output retirement acknowledgement.

use semio_framework_actor::OriginalJobOutputState;

pub(super) const MAXIMUM_RESPONSE_BYTES: usize = 192;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum QueryOutputPhase {
    Step,
    Read { length: usize, received: usize },
    Acknowledge { length: usize },
    Ready { length: usize },
    Taken,
}

pub(super) struct QueryOutput {
    phase: QueryOutputPhase,
    bytes: [u8; MAXIMUM_RESPONSE_BYTES],
}

impl Default for QueryOutput {
    fn default() -> Self {
        Self { phase: QueryOutputPhase::Step, bytes: [0; MAXIMUM_RESPONSE_BYTES] }
    }
}

impl QueryOutput {
    pub(super) fn phase(&self) -> QueryOutputPhase {
        self.phase
    }

    pub(super) fn offer(&mut self, state: OriginalJobOutputState, length: u64) -> Result<(), &'static str> {
        if self.phase != QueryOutputPhase::Step { return Err("original query already has an output offer"); }
        let length = match (state, length) {
            (OriginalJobOutputState::Running, 0) => 0,
            (OriginalJobOutputState::Done, 1..) if length <= MAXIMUM_RESPONSE_BYTES as u64 => length as usize,
            (OriginalJobOutputState::Failed, _) => return Err("original query job failed"),
            _ => return Err("original query output has an invalid length"),
        };
        self.phase = QueryOutputPhase::Read { length, received: 0 };
        Ok(())
    }

    pub(super) fn page(&mut self, offset: u64, bytes: Option<&[u8]>, closed: bool) -> Result<(), &'static str> {
        let QueryOutputPhase::Read { length, received } = self.phase else { return Err("original query has no readable output"); };
        if offset != received as u64 { return Err("original query output offset changed"); }
        match bytes {
            Some(bytes) if !closed && !bytes.is_empty() && bytes.len() <= length - received => {
                let end = received + bytes.len();
                self.bytes[received..end].copy_from_slice(bytes);
                self.phase = QueryOutputPhase::Read { length, received: end };
            }
            None if closed && received == length => self.phase = QueryOutputPhase::Acknowledge { length },
            None if !closed => {}
            _ => return Err("original query output does not match its offer"),
        }
        Ok(())
    }

    pub(super) fn acknowledge(&mut self, accepted: bool) -> Result<bool, &'static str> {
        let QueryOutputPhase::Acknowledge { length } = self.phase else { return Err("original query output has not retired"); };
        if !accepted { return Ok(false); }
        self.phase = if length == 0 { QueryOutputPhase::Step } else { QueryOutputPhase::Ready { length } };
        Ok(length != 0)
    }

    pub(super) fn discard(&mut self) {
        self.phase = QueryOutputPhase::Taken;
        self.bytes.fill(0);
    }

    pub(super) fn take(&mut self) -> Option<&[u8]> {
        let QueryOutputPhase::Ready { length } = self.phase else { return None };
        self.phase = QueryOutputPhase::Taken;
        Some(&self.bytes[..length])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct Page {
        offset: u64,
        bytes: Option<Vec<u8>>,
        #[serde(default)]
        closed: bool,
    }

    #[derive(Deserialize)]
    struct Case {
        id: String,
        state: OriginalJobOutputState,
        length: u64,
        pages: Vec<Page>,
        ack: Option<bool>,
        expect: String,
    }

    #[test]
    fn original_query_output_requires_matching_pages_and_retirement() {
        #[derive(Deserialize)]
        struct Fixture { cases: Vec<Case> }
        let fixture: Fixture = serde_json::from_str(include_str!("query-output.json")).unwrap();
        for row in fixture.cases {
            let mut output = QueryOutput::default();
            let received = (|| {
                output.offer(row.state, row.length)?;
                for page in row.pages {
                    output.page(page.offset, page.bytes.as_deref(), page.closed)?;
                }
                assert!(output.take().is_none(), "{}", row.id);
                if let Some(ack) = row.ack {
                    output.acknowledge(ack)?;
                }
                Ok::<_, &'static str>(())
            })();
            let outcome = match received {
                Err(_) => "refused",
                Ok(()) => match output.phase() {
                    QueryOutputPhase::Step => "continue",
                    QueryOutputPhase::Ready { .. } => "ready",
                    _ => "pending",
                },
            };
            assert_eq!(outcome, row.expect, "{}", row.id);
            if outcome == "ready" {
                assert_eq!(output.take(), Some([1, 2, 3].as_slice()));
                assert!(output.take().is_none());
            }
        }
    }
}
