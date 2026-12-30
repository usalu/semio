from pathlib import Path
source = (Path.cwd() / '✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/🦀️.rs').read_text()
fault = source.split('    fn fault(&mut self, message: &str) -> FillRun {', 1)[1].split('    /// 🛑️', 1)[0]
settlement = source.split('Some(FillSettled::Fault(message)) => {', 1)[1].split('\n                }', 1)[0]
assert 'self.dispatch_commit()' not in fault, 'fault dispatches before terminal preview admission'
assert 'self.last_payload.decided > 0' in settlement and 'self.dispatch_commit()' in settlement, 'settled fault must retain useful preview'
print('Fault commit follows preview retirement and cancellation guard in source')
