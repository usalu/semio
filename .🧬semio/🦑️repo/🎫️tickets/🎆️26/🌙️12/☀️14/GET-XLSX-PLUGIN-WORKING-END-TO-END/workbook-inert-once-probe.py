from pathlib import Path
p = Path(__file__).with_name('workbook-inert-gate-native.py')
s = p.read_text()
s = s.replace('let answer = check_record_grants(&mut cx, |cx| coverage.record_detached(view, item, cx));', '''let mut recorded = None;
            PERFORM.store(false, std::sync::atomic::Ordering::Relaxed);
            assert_eq!(coverage.record_detached_once(view, item, &mut recorded, &mut cx).unwrap(), WorkbookEligibilityStep::Waiting);
            assert!(recorded.is_none());
            PERFORM.store(true, std::sync::atomic::Ordering::Relaxed);
            let answer = check_record_grants(&mut cx, |cx| coverage.record_detached_once(view, item, &mut recorded, cx));
            if answer.is_ok() && recorded.is_some() {
                assert!(coverage.record_detached_once(view, item, &mut recorded, &mut cx).is_err());
                coverage.check_recorded(recorded.unwrap(), &read, &cx).unwrap();
                if previous == 0 { let mut other_gate = None; WorkbookInertGate::receive(&source, &read, &mut other_gate, &mut cx).unwrap(); assert!(other_gate.as_ref().unwrap().check_recorded(recorded.unwrap(), &read, &cx).is_err()); cx.retirement = true; WorkbookInertGate::close(&mut other_gate, &mut cx).unwrap(); cx.retirement = false; }
            }''')
s = s.replace('preamble = scope["preamble"]', """preamble = scope["preamble"]
scope["scope"]["cell"] = "/// 📍️ The raw child path" + scope["scope"]["cell"].split("/// 📍️ The raw child path", 1)[1]
preamble = preamble.replace("pub struct Effect;impl Effect{pub fn performed(&mut self,_:u64)->Result<bool,ValueError>{Ok(true)}}", "static PERFORM:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(true);pub struct Effect;impl Effect{pub fn performed(&mut self,_:u64)->Result<bool,ValueError>{Ok(PERFORM.load(std::sync::atomic::Ordering::Relaxed))}}")""")
exec(compile(s, str(p), 'exec'), {'__file__': str(p), '__name__': '__main__'})
