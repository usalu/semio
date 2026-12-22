//! 📸️ Bounded wire requests for one exact app-owned head projection capture.

const MAGIC: &[u8; 8] = b"SEMPRJ01";
/// 📏️ Maximum bytes requested in one projection page.
pub const PROJECTION_PAGE_MAXIMUM: u32 = 4096;

/// 📏️ Maximum bytes one app-level projection capture page may request or carry.
pub const PROJECTION_CAPTURE_PAGE_MAXIMUM_BYTES: u32 = 65_536;
/// 🚦️ Highest app-level projection capture state: 0 pending, 1 running, 2 ready, 3 cancelled, 4 fault.
pub const PROJECTION_CAPTURE_STATE_MAXIMUM: u8 = 4;
/// 🔑️ Bytes of one exact projection receipt.
pub const PROJECTION_RECEIPT_BYTES: usize = 32;

/// 🔢️ Splits a receipt into the four little-endian words the app-command wire carries as varints.
pub fn projection_receipt_words(receipt: &[u8; PROJECTION_RECEIPT_BYTES]) -> [u64; 4] {
    std::array::from_fn(|index| u64::from_le_bytes(receipt[index * 8..index * 8 + 8].try_into().expect("eight receipt bytes")))
}

/// 🔑️ Joins the four wire words back into the exact receipt.
pub fn projection_receipt_from_words(words: [u64; 4]) -> [u8; PROJECTION_RECEIPT_BYTES] {
    let mut receipt = [0; PROJECTION_RECEIPT_BYTES];
    for (index, word) in words.into_iter().enumerate() { receipt[index * 8..index * 8 + 8].copy_from_slice(&word.to_le_bytes()); }
    receipt
}

/// 🧾️ Whether a status carries exactly what its state allows: a ready receipt, a fault detail, nothing else.
pub fn projection_status_admissible(state: u8, receipt: &[u8], fault: &[u8]) -> bool {
    match state {
        2 => receipt.len() == PROJECTION_RECEIPT_BYTES && fault.is_empty(),
        4 => receipt.is_empty(),
        0 | 1 | 3 => receipt.is_empty() && fault.is_empty(),
        _ => false,
    }
}

/// 📬️ One operation over the original guest capture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectionAction {
    Begin { receipt: [u8; 32], maximum: u64 },
    Poll,
    Page { offset: u64, maximum: u32 },
    Acknowledge,
    Cancel,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portable_wire_and_refusals() {
        let schema: serde_json::Value = serde_json::from_str(include_str!("../projection-wire.json")).unwrap();
        let expected = schema["pollVector"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect::<Vec<_>>();
        let request = ProjectionRequest { instance: 1, sequence: 2, operation: 1, action: ProjectionAction::Poll };
        assert_eq!(request.encode().unwrap(), expected);
        assert_eq!(ProjectionRequest::decode(&expected), Some(request));
        let actions = [ProjectionAction::Begin { receipt: [7;32], maximum: 4096 }, ProjectionAction::Poll, ProjectionAction::Page { offset: 4, maximum: 4 }, ProjectionAction::Acknowledge, ProjectionAction::Cancel];
        for action in actions {
            let request = ProjectionRequest { instance: 1, sequence: 1, operation: 1, action };
            let bytes = request.encode().unwrap();
            assert_eq!(ProjectionRequest::decode(&bytes), Some(request));
            let mut trailing = bytes.clone(); trailing.push(0);
            assert!(ProjectionRequest::decode(&trailing).is_none());
            for end in 0..bytes.len() { assert!(ProjectionRequest::decode(&bytes[..end]).is_none()); }
        }
        assert!(ProjectionRequest { action: ProjectionAction::Page { offset: 0, maximum: 4097 }, ..request }.encode().is_none());
        let page = ProjectionRequest { action: ProjectionAction::Page { offset: 4, maximum: 4 }, ..request };
        let mut reply = page.encode().unwrap()[..28].to_vec();
        reply[..8].copy_from_slice(b"SEMPRJ1O");
        reply.extend_from_slice(&[3, 1]); reply.extend_from_slice(&4u64.to_le_bytes()); reply.extend_from_slice(&[1, 2]);
        assert_eq!(ProjectionReply::decode(page, &reply), Some(ProjectionReply::Page { offset: 4, terminal: true, data: &[1, 2] }));
        reply[20] = 2;
        assert_eq!(ProjectionReply::decode(page, &reply), None);
    }
}

/// 🪪️ The instance, command sequence and original capture operation travel on every request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProjectionRequest { pub instance: u32, pub sequence: u64, pub operation: u64, pub action: ProjectionAction }

impl ProjectionRequest {
    /// 📤️ Encodes only valid, bounded requests.
    pub fn encode(self) -> Option<Vec<u8>> {
        if self.instance == 0 || self.sequence == 0 || self.operation == 0 { return None; }
        let tag = match self.action {
            ProjectionAction::Begin { maximum, .. } if maximum > 0 && self.operation == self.sequence => 1,
            ProjectionAction::Poll => 2,
            ProjectionAction::Page { maximum, .. } if (1..=PROJECTION_PAGE_MAXIMUM).contains(&maximum) => 3,
            ProjectionAction::Acknowledge => 4,
            ProjectionAction::Cancel => 5,
            _ => return None,
        };
        let mut bytes = Vec::with_capacity(69);
        bytes.extend_from_slice(MAGIC); bytes.extend_from_slice(&self.instance.to_le_bytes());
        bytes.extend_from_slice(&self.sequence.to_le_bytes()); bytes.extend_from_slice(&self.operation.to_le_bytes()); bytes.push(tag);
        match self.action {
            ProjectionAction::Begin { receipt, maximum } => { bytes.extend_from_slice(&receipt); bytes.extend_from_slice(&maximum.to_le_bytes()); }
            ProjectionAction::Page { offset, maximum } => { bytes.extend_from_slice(&offset.to_le_bytes()); bytes.extend_from_slice(&maximum.to_le_bytes()); }
            _ => {}
        }
        Some(bytes)
    }

    /// 📥️ Refuses malformed, trailing or out-of-budget input.
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < 29 || &bytes[..8] != MAGIC { return None; }
        let instance = u32::from_le_bytes(bytes[8..12].try_into().ok()?);
        let sequence = u64::from_le_bytes(bytes[12..20].try_into().ok()?);
        let operation = u64::from_le_bytes(bytes[20..28].try_into().ok()?);
        let action = match (bytes[28], &bytes[29..]) {
            (1, body) if body.len() == 40 => ProjectionAction::Begin { receipt: body[..32].try_into().ok()?, maximum: u64::from_le_bytes(body[32..].try_into().ok()?) },
            (2, []) => ProjectionAction::Poll,
            (3, body) if body.len() == 12 => ProjectionAction::Page { offset: u64::from_le_bytes(body[..8].try_into().ok()?), maximum: u32::from_le_bytes(body[8..].try_into().ok()?) },
            (4, []) => ProjectionAction::Acknowledge,
            (5, []) => ProjectionAction::Cancel,
            _ => return None,
        };
        let result = Self { instance, sequence, operation, action };
        result.encode()?;
        Some(result)
    }
}

/// 📦️ A borrowed bounded reply, correlated to the submitted request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectionReply<'a> {
    Done,
    Pending,
    Ready { total: u64, receipt: [u8; 32] },
    Page { offset: u64, terminal: bool, data: &'a [u8] },
    Refused,
}

impl<'a> ProjectionReply<'a> {
    /// 📤️ Writes one reply into a pre-reserved receiver without allocating.
    pub fn encode_into(self, request: ProjectionRequest, output: &mut Vec<u8>) -> bool {
        let valid = match (self, request.action) {
            (Self::Done, ProjectionAction::Begin { .. } | ProjectionAction::Acknowledge | ProjectionAction::Cancel) => true,
            (Self::Pending | Self::Ready { .. }, ProjectionAction::Poll) => true,
            (Self::Page { offset, data, terminal }, ProjectionAction::Page { offset: expected, maximum }) => offset == expected && (1..=PROJECTION_PAGE_MAXIMUM).contains(&maximum) && data.len() <= maximum as usize && (!data.is_empty() || terminal),
            (Self::Refused, _) => true,
            _ => false,
        };
        let body = match self { Self::Ready { .. } => 40, Self::Page { data, .. } => 8 + data.len(), _ => 0 };
        if !valid || request.instance == 0 || request.sequence == 0 || request.operation == 0 || !output.is_empty() || output.capacity() < 30 + body { return false; }
        output.extend_from_slice(b"SEMPRJ1O"); output.extend_from_slice(&request.instance.to_le_bytes());
        output.extend_from_slice(&request.sequence.to_le_bytes()); output.extend_from_slice(&request.operation.to_le_bytes());
        match self {
            Self::Done => output.extend_from_slice(&[1, 0]),
            Self::Pending => output.extend_from_slice(&[2, 0]),
            Self::Ready { total, receipt } => { output.extend_from_slice(&[2, 1]); output.extend_from_slice(&total.to_le_bytes()); output.extend_from_slice(&receipt); }
            Self::Page { offset, terminal, data } => { output.extend_from_slice(&[3, u8::from(terminal)]); output.extend_from_slice(&offset.to_le_bytes()); output.extend_from_slice(data); }
            Self::Refused => output.extend_from_slice(&[4, 0]),
        }
        true
    }

    /// 📥️ Decodes a reply without copying its page and rejects changed identity or operation.
    pub fn decode(request: ProjectionRequest, bytes: &'a [u8]) -> Option<Self> {
        if bytes.len() < 30 || &bytes[..8] != b"SEMPRJ1O" || u32::from_le_bytes(bytes[8..12].try_into().ok()?) != request.instance || u64::from_le_bytes(bytes[12..20].try_into().ok()?) != request.sequence || u64::from_le_bytes(bytes[20..28].try_into().ok()?) != request.operation { return None; }
        let body = &bytes[30..];
        match (bytes[28], bytes[29], request.action) {
            (1, 0, ProjectionAction::Begin { .. } | ProjectionAction::Acknowledge | ProjectionAction::Cancel) if body.is_empty() => Some(Self::Done),
            (2, 0, ProjectionAction::Poll) if body.is_empty() => Some(Self::Pending),
            (2, 1, ProjectionAction::Poll) if body.len() == 40 => Some(Self::Ready { total: u64::from_le_bytes(body[..8].try_into().ok()?), receipt: body[8..].try_into().ok()? }),
            (3, terminal @ 0..=1, ProjectionAction::Page { offset, maximum }) if (1..=PROJECTION_PAGE_MAXIMUM).contains(&maximum) && body.len() >= 8 && body.len() - 8 <= maximum as usize => {
                let returned = u64::from_le_bytes(body[..8].try_into().ok()?);
                (returned == offset && (body.len() > 8 || terminal == 1)).then_some(Self::Page { offset, terminal: terminal == 1, data: &body[8..] })
            }
            (4, 0, _) if body.is_empty() => Some(Self::Refused),
            _ => None,
        }
    }
}
