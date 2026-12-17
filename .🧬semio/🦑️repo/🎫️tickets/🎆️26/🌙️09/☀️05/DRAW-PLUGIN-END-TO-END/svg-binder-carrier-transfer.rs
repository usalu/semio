    /// 🧺️ Moves the complete binder into a plain retirement carrier.
    pub(crate) fn into_retirement(mut self) -> SvgBindingRetirement {
        SvgBindingRetirement {
            native: std::mem::take(&mut self.native),
            output: std::mem::take(&mut self.output),
            stack: std::mem::take(&mut self.stack),
            current: self.current.take(),
            path: self.path.take(),
        }
    }
    /// 📦️ Reports whether the bound document has been handed out.
    pub(crate) fn output_taken(&self) -> bool { self.lane == 6 }
