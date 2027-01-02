//! 🧪️ Decode effects must admit both source depth and computation before writing.
use super::*;
use semio_framework_value::retained_clone::RetainedCloneGrant;

#[path="../../../🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod effect;

#[derive(Default)]
struct ReadStep {
    control: DecodeControl,
    image: RasterImage,
    steps: usize,
}

impl DecodeMachine for ReadStep {
    fn control(&self) -> &DecodeControl { &self.control }
    fn control_mut(&mut self) -> &mut DecodeControl { &mut self.control }
    fn finished(&self) -> bool { self.steps == 1 }
    fn pixels(&self) -> (usize,usize) { (self.steps,1) }
    fn copy_demand(&self) -> usize { 2 }
    fn capacity_demand(&self) -> usize { 0 }
    fn depth_demand(&self) -> usize { 5 }
    fn work_demand(&self) -> u64 { 51 }
    fn step(&mut self) -> Result<(),DecodeError> { self.steps += 1; Ok(()) }
    fn color_type(&self) -> u8 { 6 }
    fn image(&self) -> &RasterImage { &self.image }
    fn image_mut(&mut self) -> &mut RasterImage { &mut self.image }
}

#[test]
fn the_turn_respects_explicit_source_depth_and_work_before_running_the_step() {
    for row in include_str!("decode-grants.txt").lines() {
        let nums=row.split_whitespace().map(|value|value.parse::<u64>().unwrap()).collect::<Vec<_>>();
        let mut job=ReadStep::default();
        assert_eq!(job.next_depth_demand(),5);
        assert_eq!(job.next_work_unit_demand(),51);
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:2,maximum_depth:nums[0] as usize,..Default::default()};
        let (progress,receipt)=effect::with_effect(grant,nums[1],&mut None,|loan|job.advance(loan)).unwrap();
        assert_eq!(job.steps,nums[2] as usize);
        assert_eq!(progress.work,51*nums[2]);
        assert_eq!(receipt.copied_items,job.steps);
        assert_eq!(receipt.copied_bytes,2*job.steps);
    }
}
