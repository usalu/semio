//! 🧮️ Nonblocking X11 selection requests on an exclusively owned, already initialized connection.
use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use super::Action;
use super::adapter::{Atoms, Budget, Message, Transport};

/// 🔢️ X11 byte order selected during the connection's already-completed setup handshake.
#[derive(Clone, Copy)]
pub enum ByteOrder { Little, Big }
impl ByteOrder {
    fn put16(self, dst: &mut [u8], value: u16) { dst.copy_from_slice(&match self { Self::Little => value.to_le_bytes(), Self::Big => value.to_be_bytes() }); }
    fn put32(self, dst: &mut [u8], value: u32) { dst.copy_from_slice(&match self { Self::Little => value.to_le_bytes(), Self::Big => value.to_be_bytes() }); }
    fn get16(self, src: &[u8]) -> u16 { let bytes = [src[0], src[1]]; match self { Self::Little => u16::from_le_bytes(bytes), Self::Big => u16::from_be_bytes(bytes) } }
    fn get32(self, src: &[u8]) -> u32 { let bytes = [src[0], src[1], src[2], src[3]]; match self { Self::Little => u32::from_le_bytes(bytes), Self::Big => u32::from_be_bytes(bytes) } }
}

/// 🔌️ Holds the sole connection and requestor; the caller must supply verified atoms and setup authority.
/// Closing the sole connection releases the requestor and all connection-owned X11 resources.
pub struct X11Transport {
    socket: Option<UnixStream>,
    atoms: Atoms,
    order: ByteOrder,
    sequence: u16,
    sending: Option<Action>,
    send: [u8; 24],
    send_len: usize,
    send_at: usize,
    property_reply: Option<(u16, usize)>,
    recv: [u8; 4128],
    recv_len: usize,
    recv_need: usize,
    copy_at: usize,
    failed: bool,
}

impl X11Transport {
    /// 🌱️ Adopts a private connection after its setup, atom lookup and requestor creation have completed.
    /// The caller must pass the last sequence sent on this quiescent connection, retain no duplicate descriptor,
    /// and create a fresh requestor with PropertyChangeMask and no existing transfer property.
    pub fn new(socket: UnixStream, atoms: Atoms, order: ByteOrder, last_sequence: u16) -> Result<Self, (UnixStream, ())> {
        if [atoms.window, atoms.selection, atoms.target, atoms.property, atoms.incr].contains(&0) || atoms.target == atoms.incr { return Err((socket, ())); }
        if socket.set_nonblocking(true).is_err() { return Err((socket, ())); }
        Ok(Self { socket: Some(socket), atoms, order, sequence: last_sequence, sending: None, send: [0; 24], send_len: 0, send_at: 0, property_reply: None, recv: [0; 4128], recv_len: 0, recv_need: 32, copy_at: 0, failed: false })
    }
    pub(crate) fn matches_atoms(&self, atoms: Atoms) -> bool { self.atoms == atoms }
    fn prepare(&mut self, action: Action) -> Result<(), ()> {
        if self.property_reply.is_some() { return Err(()); }
        self.send.fill(0);
        let values: &[u32];
        let fields: [u32; 5];
        match action {
            Action::ConvertUtf8Selection => { self.send[0] = 24; self.send_len = 24; fields = [self.atoms.window, self.atoms.selection, self.atoms.target, self.atoms.property, 0]; values = &fields; },
            Action::ReadProperty { offset_32, length_32 } => {
                if length_32 == 0 || length_32 > 1024 { return Err(()); }
                self.send[0] = 20; self.send_len = 24; fields = [self.atoms.window, self.atoms.property, 0, offset_32, length_32]; values = &fields;
            },
            Action::DeleteProperty => { self.send[0] = 19; self.send_len = 12; fields = [self.atoms.window, self.atoms.property, 0, 0, 0]; values = &fields[..2]; },
            _ => return Err(()),
        }
        self.order.put16(&mut self.send[2..4], (self.send_len / 4) as u16);
        for (index, value) in values.iter().enumerate() { self.order.put32(&mut self.send[4 + index * 4..8 + index * 4], *value); }
        self.send_at = 0; self.sending = Some(action); Ok(())
    }
    fn send_step(&mut self, action: Action, budget: &mut Budget) -> Result<bool, ()> {
        if self.sending.is_none() {
            if action == Action::Wait { return Ok(true); }
            self.prepare(action)?;
        } else if self.sending != Some(action) { return Err(()); }
        let count = (self.send_len - self.send_at).min(budget.copy_bytes);
        if count == 0 { return Ok(false); }
        let socket = self.socket.as_mut().ok_or(())?;
        match socket.write(&self.send[self.send_at..self.send_at + count]) {
            Ok(0) => Err(()),
            Ok(count) => {
                self.send_at += count; budget.copy_bytes -= count;
                if self.send_at != self.send_len { return Ok(false); }
                self.sequence = self.sequence.wrapping_add(1);
                if let Action::ReadProperty { length_32, .. } = action { self.property_reply = Some((self.sequence, length_32 as usize * 4)); }
                self.sending = None; self.send_at = 0; self.send_len = 0; Ok(true)
            },
            Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => Ok(false),
            Err(_) => Err(()),
        }
    }
    fn receive_step(&mut self, destination: &mut [u8], budget: &mut Budget) -> Result<Option<Message>, ()> {
        if self.sending.is_some() { return Err(()); }
        if self.recv_len < self.recv_need {
            let count = (self.recv_need - self.recv_len).min(budget.copy_bytes);
            if count == 0 { return Ok(None); }
            let socket = self.socket.as_mut().ok_or(())?;
            match socket.read(&mut self.recv[self.recv_len..self.recv_len + count]) {
                Ok(0) => return Err(()),
                Ok(count) => { self.recv_len += count; budget.copy_bytes -= count; },
                Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => return Ok(None),
                Err(_) => return Err(()),
            }
            if self.recv_len < self.recv_need { return Ok(None); }
        }
        if self.recv_need == 32 && self.recv[0] & 0x7f == 1 {
            if self.recv[0] != 1 { return Err(()); }
            let (sequence, requested) = self.property_reply.ok_or(())?;
            if self.order.get16(&self.recv[2..4]) != sequence { return Err(()); }
            let words = self.order.get32(&self.recv[4..8]) as usize;
            let body = words.checked_mul(4).ok_or(())?;
            if body > requested || body > 4096 { return Err(()); }
            self.recv_need = 32 + body;
            if self.recv_len < self.recv_need { return Ok(None); }
        }
        let kind = self.recv[0] & 0x7f;
        let message = match kind {
            0 | 35 => return Err(()),
            1 => {
                let format = self.recv[1];
                let count = self.order.get32(&self.recv[16..20]) as usize;
                let width = match format { 0 if count == 0 => 0, 8 => 1, 16 => 2, 32 => 4, _ => return Err(()) };
                let length = count.checked_mul(width).ok_or(())?;
                let padded = length.checked_add(3).ok_or(())? & !3;
                if padded != self.recv_need - 32 || length > destination.len() { return Err(()); }
                let end = (self.copy_at + budget.copy_bytes.min(length - self.copy_at)).min(length);
                if format == 32 {
                    for index in self.copy_at..end {
                        let offset = index & !3;
                        destination[index] = self.order.get32(&self.recv[32 + offset..36 + offset]).to_ne_bytes()[index & 3];
                    }
                } else { destination[self.copy_at..end].copy_from_slice(&self.recv[32 + self.copy_at..32 + end]); }
                budget.copy_bytes -= end - self.copy_at;
                self.copy_at = end;
                if self.copy_at != length { return Ok(None); }
                self.property_reply = None;
                Some(Message::PropertyReply { window: self.atoms.window, property: self.atoms.property, kind: self.order.get32(&self.recv[8..12]), format, bytes_after: self.order.get32(&self.recv[12..16]), length })
            },
            31 => { let property = self.order.get32(&self.recv[20..24]); Some(Message::Selection { window: self.order.get32(&self.recv[8..12]), selection: self.order.get32(&self.recv[12..16]), target: self.order.get32(&self.recv[16..20]), property: (property != 0).then_some(property) }) },
            28 => { if self.recv[16] > 1 { return Err(()); } Some(Message::PropertyNotify { window: self.order.get32(&self.recv[4..8]), property: self.order.get32(&self.recv[8..12]), new_value: self.recv[16] == 0 }) },
            _ => None,
        };
        self.recv_len = 0; self.recv_need = 32; self.copy_at = 0; Ok(message)
    }
}

impl Transport for X11Transport {
    fn submit(&mut self, action: Action, budget: &mut Budget) -> Result<bool, ()> {
        if self.failed || self.socket.is_none() { return Err(()); }
        let result = self.send_step(action, budget); if result.is_err() { self.failed = true; } result
    }
    fn poll(&mut self, destination: &mut [u8], budget: &mut Budget) -> Result<Option<Message>, ()> {
        if self.failed || self.socket.is_none() { return Err(()); }
        let result = self.receive_step(destination, budget); if result.is_err() { self.failed = true; } result
    }
    fn close(&mut self) -> Result<bool, ()> { drop(self.socket.take()); Ok(true) }
}

impl Drop for X11Transport {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.socket.is_none(), "X11 clipboard connection requires its original funded close"); }
}

#[cfg(test)]
#[path = "🧪️tests/🧮️x11-transport.rs"]
mod tests;
