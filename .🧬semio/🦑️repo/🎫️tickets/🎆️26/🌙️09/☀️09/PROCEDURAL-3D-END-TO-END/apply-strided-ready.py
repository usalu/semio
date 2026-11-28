"""🪜️ Routes every per-unit work-loan readiness check of the job crate through the step's ClockStride instead of the raw clock import."""
from pathlib import Path
root = Path(__file__).resolve().parents[7]
job = root / "🧰️framework/🔨️modules/🧵️job"

def sub(path, old, new, count=1):
    text = path.read_text(encoding="utf8")
    assert text.count(old) == count, (path.name, old[:60], text.count(old))
    path.write_text(text.replace(old, new), encoding="utf8")

stride = job / "🕰️clock-identity-and-budget/🪜️stride/🦀️.rs"
sub(stride, "    /// 🕰️ The last reading, without reading the clock.",
"""    /// 🧬️ A copy that keeps the calibrated stride and owes its first answer a real reading: the clock a detached work loan reads, so a loan created for one effect costs one import per stride of units instead of one per unit.
    pub fn recalibrating(&self) -> Self {
        Self { remaining: 0, ..*self }
    }

    /// ⏳️ Whether the strided reading is still before `deadline_us`; a missing clock is never before it.
    pub fn before_deadline(&mut self, clock: fn() -> Option<u64>, deadline_us: u64) -> bool {
        self.read(clock).is_some_and(|now| now < deadline_us)
    }

    /// 🕰️ The last reading, without reading the clock.""")

ctx = job / "⏱️context/🦀️.rs"
sub(ctx, "let fuel=self.fuel_remaining;let deadline=self.deadline_us;let now=self.now_us;let cancel=&self.cancel;let mut ready=move||!cancel.is_cancelled_now()&&now().is_some_and(|value|value<deadline);",
         "let fuel=self.fuel_remaining;let deadline=self.deadline_us;let now=self.now_us;let cancel=&self.cancel;let mut stride=self.clock.get().recalibrating();let mut ready=move||!cancel.is_cancelled_now()&&stride.before_deadline(now,deadline);")
sub(ctx, "NativeEncoderWork{fuel:self.fuel_remaining,deadline:self.deadline_us,now:self.now_us,cancel:self.cancel_token(),performed:0}",
         "NativeEncoderWork{fuel:self.fuel_remaining,deadline:self.deadline_us,now:self.now_us,stride:self.clock.get().recalibrating(),cancel:self.cancel_token(),performed:0}")
sub(ctx, "pub struct NativeEncoderWork{fuel:u64,deadline:u64,now:fn()->Option<u64>,cancel:CancelToken,performed:u64}",
         "pub struct NativeEncoderWork{fuel:u64,deadline:u64,now:fn()->Option<u64>,stride:ClockStride,cancel:CancelToken,performed:u64}")
sub(ctx, "let fuel=self.fuel.saturating_sub(self.performed);let deadline=self.deadline;let now=self.now;let cancel=&self.cancel;let mut ready=move||!cancel.is_cancelled_now()&&now().is_some_and(|value|value<deadline);",
         "let fuel=self.fuel.saturating_sub(self.performed);let deadline=self.deadline;let now=self.now;let cancel=&self.cancel;let mut stride=self.stride;let mut ready=move||!cancel.is_cancelled_now()&&stride.before_deadline(now,deadline);")
sub(ctx, "let retirement=self.original_retirement;let deadline=self.deadline_us;let now=self.now_us;\n        let mut ready=move||retirement||now().is_some_and(|value|value<deadline);",
         "let retirement=self.original_retirement;let deadline=self.deadline_us;let now=self.now_us;let mut stride=self.clock.get().recalibrating();\n        let mut ready=move||retirement||stride.before_deadline(now,deadline);")
sub(ctx, "let Self{original_decoder,deadline_us,now_us,original_retirement,fuel_remaining,..}=self;",
         "let Self{original_decoder,deadline_us,now_us,original_retirement,fuel_remaining,clock,..}=self;")
sub(ctx, "let now=*now_us;let mut callback=|_:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|*retirement||now().is_some_and(|value|value<*original_deadline);let mut deadline=||*retirement||now().is_some_and(|value|value<*original_deadline);let mut ready=||*retirement||now().is_some_and(|value|value<*original_deadline);",
         "let now=*now_us;let seed=clock.get().recalibrating();let(mut callback_stride,mut deadline_stride,mut ready_stride)=(seed,seed,seed);let mut callback=|_:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|*retirement||callback_stride.before_deadline(now,*original_deadline);let mut deadline=||*retirement||deadline_stride.before_deadline(now,*original_deadline);let mut ready=||*retirement||ready_stride.before_deadline(now,*original_deadline);")

pump = job / "⏱️context/🪙️retirement-pump/🦀️.rs"
sub(pump, "let mut ready=move||now().is_some_and(|value|value<deadline);let before=native.actual_work();",
          "let mut stride=ClockStride::new();let mut ready=move||stride.before_deadline(now,deadline);let before=native.actual_work();", count=2)

owned = job / "⏱️context/🛬️owned/🦀️.rs"
sub(owned, "let Self{original_decoder,return_budget,retained_progress,receiving,deadline_us,now_us,original_retirement,cancel,source_turn,..}=self;",
           "let Self{original_decoder,return_budget,retained_progress,receiving,deadline_us,now_us,original_retirement,cancel,source_turn,clock,..}=self;let mut stride=clock.get().recalibrating();")
sub(owned, "let mut ready=||if retirement{*original_retirement||now_us().is_some_and(|now|now<*deadline_us)}else{!cancel.is_cancelled_now()&&now_us().is_some_and(|now|now<*deadline_us)};",
           "let mut ready=||if retirement{*original_retirement||stride.before_deadline(*now_us,*deadline_us)}else{!cancel.is_cancelled_now()&&stride.before_deadline(*now_us,*deadline_us)};")
member = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏯️tool-run/👥️member-owners-and-visitors/🦀️.rs"
sub(member, "let mut deadline=||semio_framework_job::default_now_us().is_none_or(|now|now>=self.deadline_us);",
            "let mut stride=semio_framework_job::ClockStride::new();let mut deadline=||!stride.before_deadline(semio_framework_job::default_now_us,self.deadline_us);")
print("applied")
