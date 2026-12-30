from pathlib import Path
import tomllib
base=next(Path('✏️s').rglob('*validation-pair-index'))
fr=base.parent/'🧱️validation-owned-index'/'fr.rs'
root=base/'🦀️.rs'
manifest=base/'📦️packages/🦀️rust/Cargo.toml'
lock=next(p for p in base.parents if (p/'Cargo.lock').exists())/'Cargo.lock'
s=fr.read_text()
a=next(line for line in s.splitlines() if line.strip().startswith("'cases: for"))
b=a.replace('cancel_pairs)', 'cancel_pairs,cancel_diagnostic)').replace('false,false,false)', 'false,false,false,false)').replace('true,false,false)', 'true,false,false,false)').replace('false,true,false)', 'false,true,false,false)').replace('false,false,true)]', 'false,false,true,false),(semio_ui_locale::Locale::En,\"en\",false,false,false,true)]')
assert s.count(a)==1
s=s.replace(a,b)
a='        let expected_adjacencies:Vec<_>='
b='''        use semio_s_artifact_architect_program_registers::standards::v1::subsets::any::schema::registers::{AdjacencyKind,SeparationKind};
        program.adjacencies[1].kind=AdjacencyKind::Required;program.adjacencies[1].distance_min_m=Some(3.0);program.adjacencies[1].distance_max_m=Some(1.0);program.adjacencies[1].level_constraint=Some("Geschoss😀".repeat(90));program.adjacencies[1].separations=vec![SeparationKind::Visual;80];program.adjacencies[1].separations.push(SeparationKind::Fire);
        program.adjacencies[2].kind=AdjacencyKind::Prohibited;program.adjacencies[2].distance_min_m=Some(4.0);program.adjacencies[2].distance_max_m=Some(1.0);program.adjacencies[2].level_constraint=Some(format!("{}!","Geschoss😀".repeat(90)));program.adjacencies[2].separations=vec![SeparationKind::Visual;80];program.adjacencies[2].separations.push(SeparationKind::Circulation);
        let expected_pair_diagnostics:Vec<_>=validate_plugin_localized(&program,locale).into_iter().filter(|d|d.code=="adjacency.conflict").collect();
''' + a
assert s.count(a)==1
s=s.replace(a,b)
a='        pairs_index.begin_close();for _ in 0..20000'
b='''        use semio_s_artifact_architect_program_validation_pairs::{OwnedAdjacencyDiagnostics,OwnedAdjacencyDiagnosticStep};
        let mut diagnostic_slot=None;let mut denied=quoted_grant(OwnedAdjacencyDiagnostics::admission_demand().unwrap());denied.maximum_items=0;
        assert!(!caller.turn(denied,|cx|OwnedAdjacencyDiagnostics::admit(&pairs_index,&index,&owner,revision,locale,&mut diagnostic_slot,cx).map_err(OriginalTurnFailure::from)).unwrap());
        assert!(caller.turn(quoted_grant(OwnedAdjacencyDiagnostics::admission_demand().unwrap()),|cx|OwnedAdjacencyDiagnostics::admit(&pairs_index,&index,&owner,revision,locale,&mut diagnostic_slot,cx).map_err(OriginalTurnFailure::from)).unwrap());
        let diagnostic=diagnostic_slot.as_mut().unwrap();let mut actual_pair_diagnostics=Vec::new();let mut completed=false;let mut cancelled_partial=false;
        assert_eq!(caller.turn(stock(),|cx|diagnostic.step(&mut pairs_index,&index,&wrong,&revision,cx)).unwrap(),OwnedAdjacencyDiagnosticStep::SourceRefused);
        assert_eq!(caller.turn(stock(),|cx|diagnostic.step(&mut pairs_index,&index,&owner,&[8;32],cx)).unwrap(),OwnedAdjacencyDiagnosticStep::SourceRefused);
        for _ in 0..300000 {let d=diagnostic.step_demand(&pairs_index,&owner,&revision).unwrap();let step=caller.turn(quoted_grant(d),|cx|diagnostic.step(&mut pairs_index,&index,&owner,&revision,cx)).unwrap();
         if cancel_diagnostic&&diagnostic.has_partial(){caller.cancel().cancel_now();let mut untouched=ControlledRetirement::<ProgramDiagnostic>::empty();assert_eq!(caller.retirement_turn(stock(),|cx|diagnostic.take(&pairs_index,&index,&owner,&revision,&mut untouched,cx)).unwrap(),OwnedAdjacencyDiagnosticStep::Cancelled);assert!(untouched.terminal_is_empty());cancelled_partial=true;break}
         match step{OwnedAdjacencyDiagnosticStep::Progress=>{},OwnedAdjacencyDiagnosticStep::Complete=>{completed=true;break},OwnedAdjacencyDiagnosticStep::Ready=>{let mut receiver=ControlledRetirement::<ProgramDiagnostic>::empty();let d=diagnostic.take_demand(&pairs_index,&owner,&revision).unwrap();let mut denied=quoted_grant(d);denied.maximum_items=0;assert_eq!(caller.turn(denied,|cx|diagnostic.take(&pairs_index,&index,&owner,&revision,&mut receiver,cx)).unwrap(),OwnedAdjacencyDiagnosticStep::Pending);assert!(receiver.terminal_is_empty());assert_eq!(caller.turn(quoted_grant(d),|cx|diagnostic.take(&pairs_index,&index,&owner,&revision,&mut receiver,cx)).unwrap(),OwnedAdjacencyDiagnosticStep::Diagnostic);actual_pair_diagnostics.push(receiver.original().unwrap().clone());assert!(caller.turn(stock(),|cx|Ok(diagnostic.take(&pairs_index,&index,&owner,&revision,&mut receiver,cx).is_err())).unwrap());for _ in 0..4096{if receiver.terminal_is_empty(){break}caller.retirement_turn(stock(),|cx|{let grant=cx.retained_grant();let Some((poll,_))=cx.with_original_effect(grant,|_,effect|receiver.step(4096,effect))? else{return Ok(())};if let RetainedWorkPoll::Complete(turn)=poll{cx.consume_retained(turn.result.map_err(OriginalTurnFailure::from)?.progress())?;}Ok(())}).unwrap()}assert!(receiver.terminal_is_empty())},other=>panic!("unexpected adjacency diagnostic: {other:?}")}
        }
        if cancel_diagnostic{assert!(cancelled_partial)}else{assert!(completed);assert_eq!(actual_pair_diagnostics,expected_pair_diagnostics)}
        diagnostic.begin_close();for _ in 0..4096{if diagnostic.diagnostic_empty(){break}caller.retirement_turn(stock(),|cx|diagnostic.close_step(&pairs_index,&index,&owner,&revision,4096,cx).map(|_|())).unwrap()}assert!(diagnostic.diagnostic_empty());
        assert!(caller.retirement_turn(quoted_grant(OwnedAdjacencyDiagnostics::walk_retirement_demand()),|cx|diagnostic.retire_walk(&pairs_index,&index,&owner,&revision,cx).map_err(OriginalTurnFailure::from)).unwrap());
        assert!(caller.retirement_turn(quoted_grant(OwnedAdjacencyDiagnostics::retirement_demand()),|cx|OwnedAdjacencyDiagnostics::retire(&mut diagnostic_slot,&pairs_index,&index,&owner,&revision,cx).map_err(OriginalTurnFailure::from)).unwrap());
''' + a
assert s.count(a)==1
s=s.replace(a,b)
a='        assert!(caller.turn(stock(),|cx|OwnedFollowingRelationships::admit(&index,&owner,revision,locale,&mut slot,cx).map_err(OriginalTurnFailure::from)).unwrap());let mut cancelled=slot.take().unwrap();'
b='''        if cancel_diagnostic{let(source,mut arena,_,_)=index.into_parts();assert!(source.release(&owner).is_ok());arena.begin_close();for _ in 0..4096{if arena.terminal_is_empty(){break}caller.retirement_turn(stock(),|cx|{let g=cx.retained_grant();let Some((poll,_))=cx.with_original_effect(g,|_,e|arena.close_step(4096,e))? else{return Ok(())};if let RetainedWorkPoll::Complete(turn)=poll{cx.consume_retained(turn.result.map_err(OriginalTurnFailure::from)?.progress())?;}Ok(())}).unwrap()}assert!(arena.terminal_is_empty());caller.retire(stock());continue 'cases}
''' + a
assert s.count(a)==1
s=s.replace(a,b)
m=manifest.read_text()
extra='''semio-s-artifact-architect-program-adjacency = { path = "../../../../⚡️adjacency/📦️packages/🦀️rust" }
semio-s-artifact-architect-program-tests = { path = "../../../../../🧪️tests/🔬️unit/📦️packages/🦀️rust" }
semio-ui-locale = { path = "../../../../../../../../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🌐️locale/📦️packages/🦀️rust" }
'''
assert 'semio-s-artifact-architect-program-adjacency =' not in m
m+=extra
l=lock.read_text()
start=l.index('name = "semio-s-artifact-architect-program-validation-pairs"')
end=l.index('\n[[package]]',start)
section=l[start:end]
for dep in ('semio-s-artifact-architect-program-adjacency','semio-s-artifact-architect-program-tests','semio-ui-locale'):
 assert f' "{dep}",' not in section
section=section.replace(' "semio-framework-value",',' "semio-framework-value",\n "semio-s-artifact-architect-program-adjacency",',1)
section=section.replace(' "semio-s-artifact-architect-program-snapshot",',' "semio-s-artifact-architect-program-snapshot",\n "semio-s-artifact-architect-program-tests",',1)
section=section.replace(' "semio-s-artifact-architect-program-validation-owned",',' "semio-s-artifact-architect-program-validation-owned",\n "semio-ui-locale",',1)
l=l[:start]+section+l[end:]
r=root.read_text()
assert 'mod writer;' not in r and 'mod producer;' not in r
r+='\nmod writer;\nmod producer;\npub use producer::{OwnedAdjacencyDiagnosticStep,OwnedAdjacencyDiagnostics};\n'
tomllib.loads(m);tomllib.loads(l)
manifest.write_text(m);lock.write_text(l);fr.write_text(s);root.write_text(r)
print('mounted paid adjacency producer and focused handoff regression')
