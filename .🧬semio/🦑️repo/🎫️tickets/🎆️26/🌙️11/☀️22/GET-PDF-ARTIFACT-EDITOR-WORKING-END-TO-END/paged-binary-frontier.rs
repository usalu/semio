use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};

impl PagedBinarySource {
    pub fn advance_to(
        &mut self,
        source: &str,
        output: &mut [u8],
        grant: RetainedCloneGrant,
        maximum_work: u64,
    ) -> Result<usize, BinarySourceError> {
        self.last_progress = RetainedCloneProgress::default();
        self.last_work = 0;
        self.last_output_bytes = 0;
        self.check()?;
        if source.len() != self.source_length || source.as_ptr() as usize != self.source_identity {
            return Err(invalid("Original binary source changed"));
        }
        let mut written = 0;
        while grant.maximum_depth > 0
            && self.last_progress.copied_items < grant.maximum_items
            && self.last_work < maximum_work
            && self.phase != "complete"
        {
            if self.phase == "decode" && written == output.len() && self.bytes < self.total_bytes { break; }
            let copy_left = grant.maximum_copy_bytes - self.last_progress.copied_bytes;
            if self.pending_start < self.pending_end {
                let count = (self.pending_end - self.pending_start).min(output.len() - written).min(copy_left);
                if count == 0 { break; }
                let end = self.pending_start + count;
                output[written..written + count].copy_from_slice(&self.pending[self.pending_start..end]);
                self.pending_start = end;
                self.bytes += count;
                written += count;
                self.last_output_bytes = written;
                self.last_progress.copied_bytes += count;
                self.last_progress.copied_items += 1;
                self.last_work += 1;
                continue;
            }

            let closing_header = self.phase == "header" && self.at < DATA_URL_HEADER_LIMIT && source.as_bytes().get(self.at) == Some(&b',');
            let work = if closing_header { self.at as u64 + 1 } else { 1 };
            if copy_left < 32 || work > maximum_work - self.last_work { break; }
            self.last_progress.copied_bytes += 32;
            self.last_progress.copied_items += 1;
            self.last_work += work;
            let result = if self.work >= self.max_work {
                Err(invalid("Binary source work limit exceeded"))
            } else if self.phase == "header" {
                self.header_step(source)
            } else {
                self.source_step(source)
            };
            if let Err(error) = result {
                self.failed = Some(error.clone());
                return Err(error);
            }
            self.work += 1;
        }
        Ok(written)
    }
}
