//! 🖌️ Borrowed passes and actual completion keep the encoder and issuing session alive.
use super::*;
pub struct CommandEncoder{pub(super) raw:wgpu::CommandEncoder,pub(super) session:Session}
#[derive(Debug)]
pub struct CommandBuffer{raw:wgpu::CommandBuffer,session:Session}
pub struct RenderPass<'a>{raw:wgpu::RenderPass<'a>,session:Session}
pub struct Submission{session:Session,completed:Arc<AtomicBool>}
impl Submission{
    pub fn complete(&self)->bool{self.completed.load(Ordering::Acquire)}
    /// 📏️ The completion callback has released its reference.
    pub fn completion_unshared(&self)->bool{Arc::strong_count(&self.completed)==1}
    pub fn poll(&self)->Result<bool,ResourceFault>{self.session.0.device.poll(wgpu::PollType::Poll).map_err(|_|ResourceFault::Backend("submission poll"))?;Ok(self.complete())}
}
impl Queue{
    pub fn submit(&self,command:CommandBuffer)->Result<Submission,OwnedFailure<CommandBuffer>>{
        self.submit_with_completion(command,Arc::new(AtomicBool::new(false)))
    }
    /// 📬️ Submits with the caller's already admitted completion allocation.
    pub fn submit_with_completion(&self,command:CommandBuffer,completed:Arc<AtomicBool>)->Result<Submission,OwnedFailure<CommandBuffer>>{
        if let Err(fault)=self.session.check(&command.session){return Err(OwnedFailure::Returned{fault,resource:command});}
        if completed.load(Ordering::Acquire)||Arc::strong_count(&completed)!=1{return Err(OwnedFailure::Returned{fault:ResourceFault::InvalidDescriptor("fresh completion allocation"),resource:command});}
        self.session.0.queue.submit(Some(command.raw));
        let witness=completed.clone();
        self.session.0.queue.on_submitted_work_done(move||witness.store(true,Ordering::Release));
        Ok(Submission{session:self.session.clone(),completed})
    }
}
impl CommandEncoder{
    pub fn finish(self)->CommandBuffer{CommandBuffer{raw:self.raw.finish(),session:self.session}}
    /// 📋️ Records an aligned, bounded copy between buffers issued by this session.
    pub fn try_copy_buffer(&mut self,source:&Buffer,source_offset:u64,target:&Buffer,target_offset:u64,size:u64)->Result<(),ResourceFault>{
        self.session.check(&source.session)?;self.session.check(&target.session)?;
        if !valid_buffer_copy(source.size(),source_offset,target.size(),target_offset,size)||Arc::ptr_eq(&source.identity,&target.identity)||!source.raw.usage().contains(wgpu::BufferUsages::COPY_SRC)||!target.raw.usage().contains(wgpu::BufferUsages::COPY_DST){return Err(ResourceFault::InvalidDescriptor("bounded aligned buffer copy"));}
        self.raw.copy_buffer_to_buffer(&source.raw,source_offset,&target.raw,target_offset,size);Ok(())
    }
    pub fn try_begin_render_pass<'a>(&'a mut self,descriptor:&RenderPassDescriptor<'_>)->Result<RenderPass<'a>,ResourceFault>{
        if descriptor.color_attachments.len()>8||descriptor.timestamp_writes.is_some()||descriptor.occlusion_query_set.is_some(){return Err(ResourceFault::InvalidDescriptor("bounded render pass"));}
        for attachment in descriptor.color_attachments.iter().flatten(){self.session.check(&attachment.view.session)?;if let Some(resolve)=attachment.resolve_target{self.session.check(&resolve.session)?;}}
        if let Some(attachment)=&descriptor.depth_stencil_attachment{self.session.check(&attachment.view.session)?;}
        let colors:Vec<_>=descriptor.color_attachments.iter().map(|attachment|attachment.as_ref().map(|attachment|wgpu::RenderPassColorAttachment{view:&attachment.view.raw,depth_slice:attachment.depth_slice,resolve_target:attachment.resolve_target.map(|target|&target.raw),ops:conversion::operations(attachment.ops,conversion::color)})).collect();
        let depth=descriptor.depth_stencil_attachment.as_ref().map(|attachment|wgpu::RenderPassDepthStencilAttachment{view:&attachment.view.raw,depth_ops:attachment.depth_ops.map(|ops|conversion::operations(ops,|value|value)),stencil_ops:attachment.stencil_ops.map(|ops|conversion::operations(ops,|value|value))});
        Ok(RenderPass{raw:self.raw.begin_render_pass(&wgpu::RenderPassDescriptor{label:descriptor.label,color_attachments:&colors,depth_stencil_attachment:depth,timestamp_writes:None,occlusion_query_set:None,multiview_mask:descriptor.multiview_mask}),session:self.session.clone()})
    }
    pub fn begin_render_pass<'a>(&'a mut self,descriptor:&RenderPassDescriptor<'_>)->RenderPass<'a>{self.try_begin_render_pass(descriptor).expect("same-session render attachments")}
    pub fn copy_texture_to_texture(&mut self,source:TexelCopyTextureInfo<'_>,target:TexelCopyTextureInfo<'_>,extent:Extent3d){self.session.check(&source.texture.session).expect("same-session copy source");self.session.check(&target.texture.session).expect("same-session copy target");self.raw.copy_texture_to_texture(conversion::texture_copy(source),conversion::texture_copy(target),conversion::extent(extent));}
    pub fn copy_texture_to_buffer(&mut self,source:TexelCopyTextureInfo<'_>,target:TexelCopyBufferInfo<'_>,extent:Extent3d){self.session.check(&source.texture.session).expect("same-session readback source");self.session.check(&target.buffer.session).expect("same-session readback target");self.raw.copy_texture_to_buffer(conversion::texture_copy(source),wgpu::TexelCopyBufferInfo{buffer:&target.buffer.raw,layout:conversion::copy_layout(target.layout)},conversion::extent(extent));}
}
fn valid_buffer_copy(source_size:u64,source_offset:u64,target_size:u64,target_offset:u64,size:u64)->bool{
    size>0&&size%4==0&&source_offset%4==0&&target_offset%4==0&&source_offset.checked_add(size).is_some_and(|end|end<=source_size)&&target_offset.checked_add(size).is_some_and(|end|end<=target_size)
}
impl RenderPass<'_>{
    pub fn set_pipeline(&mut self,pipeline:&RenderPipeline){self.session.check(&pipeline.session).expect("same-session pass pipeline");self.raw.set_pipeline(&pipeline.raw);}
    pub fn set_bind_group(&mut self,index:u32,group:&BindGroup,offsets:&[u32]){self.session.check(&group.session).expect("same-session pass bindings");assert!(offsets.len()<=32,"bounded dynamic offsets");self.raw.set_bind_group(index,&group.raw,offsets);}
    pub fn set_vertex_buffer(&mut self,index:u32,buffer:BufferSlice<'_>){self.session.check(&buffer.buffer.session).expect("same-session vertex buffer");self.raw.set_vertex_buffer(index,buffer.raw());}
    pub fn set_index_buffer(&mut self,buffer:BufferSlice<'_>,format:IndexFormat){self.session.check(&buffer.buffer.session).expect("same-session index buffer");self.raw.set_index_buffer(buffer.raw(),conversion::index_format(format));}
    pub fn set_scissor_rect(&mut self,x:u32,y:u32,width:u32,height:u32){self.raw.set_scissor_rect(x,y,width,height);}
    pub fn set_viewport(&mut self,x:f32,y:f32,width:f32,height:f32,near:f32,far:f32){self.raw.set_viewport(x,y,width,height,near,far);}
    pub fn set_stencil_reference(&mut self,value:u32){self.raw.set_stencil_reference(value);}
    pub fn draw(&mut self,vertices:std::ops::Range<u32>,instances:std::ops::Range<u32>){self.raw.draw(vertices,instances);}
    pub fn draw_indexed(&mut self,indices:std::ops::Range<u32>,base:i32,instances:std::ops::Range<u32>){self.raw.draw_indexed(indices,base,instances);}
}

#[cfg(test)]
mod copy_tests {
    use super::valid_buffer_copy;
    #[test]
    fn bounded_aligned_copy_vectors() {
        for line in include_str!("🧪️tests/copy.csv").lines() {
            let values: Vec<u64> = line.split(',').map(|value| value.parse().unwrap()).collect();
            assert_eq!(valid_buffer_copy(values[0], values[1], values[2], values[3], values[4]), values[5] == 1, "{line}");
        }
    }
}
