#!/usr/bin/env python3
"""🔁️ A post frame that became ready in an earlier Source turn is re-bound to the current turn of its own Work before it is
transferred; the transfer check itself stays strict and names what failed: apply.py --root <tree> [--check]."""
import pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index('--root') + 1])
check = '--check' in sys.argv
F = root / '🧰️framework'
FRAME = F / '🔨️modules/🌱️value/🛬️decode/🏭️construction/📦️effect/🧳️frame/🦀️.rs'
STORE = F / '🛍️products/💻️os/🔨️modules/🏪️store'
POST = STORE / '🔁️replay/🎮️operation/🧬️native/👁️post/🦀️.rs'
LAW = STORE / '🏗️initialization/🔁️replay/🧪️tests/🔬️unit/🦀️.rs'
planned, problems = {}, []


def replace(path, old, new, marker):
    text = planned.get(path, path.read_text())
    if marker in text:
        return
    if text.count(old) != 1:
        problems.append(f'{path.relative_to(root)}: expected one match, found {text.count(old)}: {old[:90]!r}')
        return
    planned[path] = text.replace(old, new)


replace(FRAME, '''  if output.is_some()||!self.transfer_ready()||!self.binding.is_some_and(|binding|binding.matches_effect(effect)){return Ok(reply.complete(Err(Self::invalid("transfer requires an empty output, a transfer-ready frame and a binding matching the effect").into())))}
''', '''  if let Some(reason)=if output.is_some(){Some("transfer requires an empty output")}else if !self.transfer_ready(){Some("transfer requires a transfer-ready frame")}else if !self.binding.is_some_and(|binding|binding.matches_effect(effect)){Some("transfer requires a frame bound to the Work and Source turn of the effect")}else{None}{return Ok(reply.complete(Err(Self::invalid(reason).into())))}
''', 'transfer requires a frame bound to the Work and Source turn of the effect')
replace(FRAME, ''' /// 📤️ Transfers every original cause only through a funded effect from the same genuine Work owner.
''', ''' /// 🔁️ Re-binds a transfer-ready frame to the current Source turn of the Work it is bound to, for an owner that resumes a
 /// result which became ready in an earlier turn. Any other state, Work scope or issuer is left as it is, so the transfer
 /// still refuses it.
 pub fn rebind_ready_to_turn(&mut self,effect:&RetainedAllocationEffect<'_>){self.rebind_ready_to(OriginalWorkBindingIdentity::from_effect(effect))}
 /// 🛂️ The rule of the re-bind: only a transfer-ready frame follows, and only the Work scope and issuer it is bound to.
 fn rebind_ready_to(&mut self,current:OriginalWorkBindingIdentity){
  if !self.transfer_ready(){return}
  if self.binding.is_some_and(|bound|bound.same_work(&current)){self.binding=Some(current);}
 }
 /// 📤️ Transfers every original cause only through a funded effect from the same genuine Work owner.
''', 'pub fn rebind_ready_to_turn')
replace(POST, 'let mut reply=None;drop(self.frame.transfer_into(&mut self.outcome,effect,', 'self.frame.rebind_ready_to_turn(effect);\n  let mut reply=None;drop(self.frame.transfer_into(&mut self.outcome,effect,', 'self.frame.rebind_ready_to_turn(effect);')

FRAME_LAW = ''' #[test]
 fn a_ready_frame_is_rebound_only_to_a_later_turn_of_its_own_work(){
__WORK__
  let source=OriginalSourceTurnIssuer::new();let turn=source.issue().unwrap();let later_turn=source.issue().unwrap();
  let mut own=OriginalWorkAuthority::new(Work);let mut foreign=OriginalWorkAuthority::new(Work);
  let mut resident=OriginalWorkState::fresh();let mut foreign_resident=OriginalWorkState::fresh();let mut replaced=OriginalWorkState::fresh();
  macro_rules! identity{($authority:expr,$state:ident,$context:expr)=>{{let mut context=$context;let mut found=None;$authority.with_loan(&mut context,|loan|{let mut loan=loan.reborrow();let mut original=OriginalWork{state:$state.take(),recipient:Some(&mut loan)};found=Some(OriginalWorkBorrow::new(&mut original).binding_identity().unwrap());$state=original.state.take();}).unwrap();found.unwrap()}}}
  let bound=identity!(own,resident,(&source,&turn));let later=identity!(own,resident,(&source,&later_turn));let other=identity!(foreign,foreign_resident,(&source,&turn));let renewed=identity!(own,replaced,(&source,&later_turn));
  assert!(!bound.same_work(&renewed),"another Work state under the same authority is another Work: {bound:?} {renewed:?}");
  assert!(bound!=later,"another Source turn is another identity: {bound:?} {later:?}");
  assert!(!bound.same_work(&other),"a foreign Work is told apart: {bound:?} {other:?}");
  assert!(bound.same_work(&later),"a later turn of one Work is the same Work: {bound:?} {later:?}");
  let mut frame=NativeReceivingEffect::<ValueError>::empty();
  frame.binding=Some(bound);frame.rebind_ready_to(later);assert!(frame.binding==Some(bound),"a frame that is not ready, a cancelled one, is left as it is");
  frame.ready=true;frame.phase=NativeReceivingEffectPhase::Settled;
  frame.rebind_ready_to(other);assert!(frame.binding==Some(bound),"a foreign Work never takes a ready frame over");
  frame.rebind_ready_to(later);assert!(frame.binding==Some(later),"a later turn of its own Work does");
  frame.ready=false;frame.phase=NativeReceivingEffectPhase::Empty;frame.binding=None;
  frame.rebind_ready_to(later);assert!(frame.binding.is_none()&&!frame.transfer_ready(),"a transferred frame is not bound again");
 }

'''
text = planned.get(FRAME, FRAME.read_text())
if 'a_ready_frame_is_rebound_only_to_a_later_turn' not in text:
    anchor = ' #[test]\n fn settled_discard_quotes_and_claims_exactly_its_unreported_child_work(){\n'
    if text.count(anchor) != 1:
        problems.append(f'frame law: anchor found {text.count(anchor)} times')
    else:
        work = text[text.index(anchor) + len(anchor):].split('\n', 1)[0]
        work = work[:work.index('\n') if '\n' in work else len(work)]
        planned[FRAME] = text.replace(anchor, FRAME_LAW.replace('__WORK__', work) + anchor)
if problems:
    sys.exit('\n'.join(problems))
for path, text in planned.items():
    print(('would change ' if check else 'changed ') + str(path.relative_to(root)))
    if not check:
        path.write_text(text)
if not planned:
    print('already applied')
