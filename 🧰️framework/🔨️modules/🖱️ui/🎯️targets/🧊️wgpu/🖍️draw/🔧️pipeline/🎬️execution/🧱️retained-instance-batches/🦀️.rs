//! 🧱️ Retained instance batches: one GPU instance buffer per batch, filled run by run and rewritten only where an instance changed, drawn with one instanced call. See [`super`].

use super::*;

/// 🔢️ Instances one retained batch buffer holds at most.
pub const RETAINED_INSTANCE_CAPACITY: u32 = 262_144;

/// 🧱️ The instance records of one batch as they stay on the GPU between frames; only the runs that changed are written again.
#[derive(Default)]
pub struct RetainedInstanceBuffer {
    buffer: Option<gpu_device::Buffer>,
    capacity: u32,
    count: u32,
    filled: u32,
}

impl RetainedInstanceBuffer {
    /// 🩹️ Writes `records` from index `first` of a batch of `count` instances. A new count starts the batch over; runs beyond the filled prefix must continue it, so that the prefix stays drawable while the rest arrives.
    pub fn write(&mut self, device: &gpu_device::Device, queue: &gpu_device::Queue, count: u32, first: u32, records: &[World3dGpuInstance]) -> Result<(), &'static str> {
        if count > RETAINED_INSTANCE_CAPACITY {
            return Err("retained instance batch exceeds its capacity");
        }
        let end = u32::try_from(records.len()).ok().and_then(|length| first.checked_add(length)).filter(|end| *end <= count).ok_or("retained instance run leaves its batch")?;
        let filled = if count == self.count { self.filled } else { 0 };
        if first > filled {
            return Err("retained instance run skips records that were never written");
        }
        if count > self.capacity {
            self.capacity = count.next_power_of_two();
            let size = u64::from(self.capacity) * size_of::<World3dGpuInstance>() as u64;
            self.buffer = Some(device.create_buffer(&gpu_device::BufferDescriptor { label: Some("world3d_retained_instances"), size, usage: gpu_device::BufferUsages::VERTEX | gpu_device::BufferUsages::COPY_DST, mapped_at_creation: false }));
        }
        self.count = count;
        self.filled = filled.max(end);
        if let Some(buffer) = self.buffer.as_ref().filter(|_| !records.is_empty()) {
            queue.write_buffer(buffer, u64::from(first) * size_of::<World3dGpuInstance>() as u64, bytemuck::cast_slice(records));
        }
        Ok(())
    }

    /// 🖼️ The filled records and their number, or `None` while nothing is drawable.
    pub fn drawable(&self) -> Option<(gpu_device::BufferSlice<'_>, u32)> {
        let buffer = self.buffer.as_ref().filter(|_| self.filled > 0)?;
        Some((buffer.slice(0..u64::from(self.filled) * size_of::<World3dGpuInstance>() as u64), self.filled))
    }
}
