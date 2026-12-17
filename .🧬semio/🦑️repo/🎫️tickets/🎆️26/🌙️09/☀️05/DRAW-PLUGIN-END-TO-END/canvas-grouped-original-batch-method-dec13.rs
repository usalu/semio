    fn close_original(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(bool,RetainedCloneProgress),semio_framework_value::ValueError>{
        if self.hit_control.is_none() {
            if let MountedPainter::Retiring(close)=&mut self.painter {
                let (state,progress)=close.close_batch(effect,16).map_err(|failure|failure.into_value_error())?;
                if matches!(state,CanvasPainterCloseStep::Complete){self.painter=MountedPainter::Empty;return Ok((true,progress))}
                return Ok((false,progress));
            }
        }
        let grant=effect.grant();let demand=self.next_close_demand();
        if !covers(grant,demand)||!effect.performed(1)?{return Ok((false,Default::default()))}
        Ok(self.close_step(demand))
    }

