/// 🧩 Holds an incomplete UTF-8 scalar between two clipboard payload pages.
#[derive(Default)]
pub struct ClipboardUtf8Page {
    tail: [u8; 4],
    present: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct InvalidClipboardUtf8;

impl ClipboardUtf8Page {
    pub fn pending_bytes(&self) -> usize {
        self.present
    }

    pub fn append(&mut self, mut bytes: &[u8], output: &mut String) -> Result<(), InvalidClipboardUtf8> {
        while self.present != 0 {
            let Some((&byte, rest)) = bytes.split_first() else { return Ok(()) };
            if self.present >= self.tail.len() {
                return Err(InvalidClipboardUtf8);
            }
            self.tail[self.present] = byte;
            self.present += 1;
            bytes = rest;
            match std::str::from_utf8(&self.tail[..self.present]) {
                Ok(scalar) => {
                    output.push_str(scalar);
                    self.present = 0;
                }
                Err(error) if error.error_len().is_none() => {}
                Err(_) => return Err(InvalidClipboardUtf8),
            }
        }
        match std::str::from_utf8(bytes) {
            Ok(valid) => output.push_str(valid),
            Err(error) if error.error_len().is_none() => {
                let (prefix, tail) = bytes.split_at(error.valid_up_to());
                output.push_str(std::str::from_utf8(prefix).map_err(|_| InvalidClipboardUtf8)?);
                self.tail[..tail.len()].copy_from_slice(tail);
                self.present = tail.len();
            }
            Err(_) => return Err(InvalidClipboardUtf8),
        }
        Ok(())
    }

    pub fn finish(&self) -> Result<(), InvalidClipboardUtf8> {
        if self.present == 0 { Ok(()) } else { Err(InvalidClipboardUtf8) }
    }
}
