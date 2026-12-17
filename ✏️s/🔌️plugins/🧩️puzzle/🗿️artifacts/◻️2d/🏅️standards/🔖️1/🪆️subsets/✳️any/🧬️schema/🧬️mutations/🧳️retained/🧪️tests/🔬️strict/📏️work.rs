//! 📏️ The quote of one selection turn does not depend on how many rows or targets the selection runs over: 2 versus 200 extra nodes and 2 versus 200 extra targets give the same maximum work, copy bytes and depth per turn, in the decision and in the inverse.
use super::*;

fn crowded(extra:usize)->Puzzle2dSnapshot{
    let mut base=strict_corpus()["base"].clone();
    for at in 0..extra{base["nodes"].as_array_mut().unwrap().push(serde_json::json!({"id":format!("x{at:05}"),"anchor":"fixed","x":at as f64,"y":0.0,"handles":[]}))}
    serde_json::from_value(base).unwrap()
}

fn selection(kind:&str,extra:usize)->Puzzle2dMutation{
    let mut targets=vec!["a".to_string(),"b".to_string(),"r1".to_string()];
    targets.extend((0..extra).map(|at|format!("t{at:05}{}","x".repeat(36))));
    let body=match kind{
        "drag"=>serde_json::json!({"mutation":"dragSelection","targets":targets,"dx":1.0,"dy":2.0}),
        "rotate"=>serde_json::json!({"mutation":"rotateSelection","targets":targets,"pivotX":0.0,"pivotY":0.0,"angle":1.0}),
        _=>serde_json::json!({"mutation":"scaleSelection","targets":targets,"pivotX":0.0,"pivotY":0.0,"factor":2.0}),
    };
    serde_json::from_value(body).unwrap()
}

fn quotes(m:&Puzzle2dMutation,base:Puzzle2dSnapshot)->(usize,u64,usize,usize){quoted(m,base).0}

fn quoted(m:&Puzzle2dMutation,base:Puzzle2dSnapshot)->((usize,u64,usize,usize),String,Vec<(usize,String)>){
    let mut caps=Vec::new();
    let mut run=Run::new(m,UNITS).on(base);
    let (mut turns,mut work,mut copy,mut depth)=(0usize,0u64,0usize,0usize);
    let mut at=String::new();
    loop{
        let d=run.prep.as_ref().unwrap().decision_demand(run.command.borrow(),run.before.borrow(),BODY,UNITS).unwrap();
        let w=run.prep.as_ref().unwrap().decision_work_demand(run.command.borrow(),run.before.borrow(),BODY,UNITS).unwrap();
        if w>work{at=format!("decision {}",run.prep.as_ref().unwrap().turn_state())}
        caps.push((d.capacity_bytes,format!("decision {}",run.prep.as_ref().unwrap().turn_state())));
        work=work.max(w);copy=copy.max(d.copy_bytes);depth=depth.max(d.depth);
        turns+=1;
        if matches!(run.decide_once(),RetainedCloneStep::Complete(_)){break}
        assert!(turns<1_000_000,"selection decision stalled");
    }
    let diff=match run.prep().take_decision(){RetainedMutationDecision::Admitted(diff,_)=>diff,RetainedMutationDecision::Refused(_)=>panic!("the crowded selection is refused")};
    let source=FixtureSource::from_owner(diff);
    let mut inverse_turns=0usize;
    loop{
        let d=run.prep.as_ref().unwrap().inverse_demand(run.command.borrow(),run.before.borrow(),source.borrow(),BODY,UNITS).unwrap();
        let w=run.prep.as_ref().unwrap().inverse_work_demand(run.command.borrow(),run.before.borrow(),source.borrow(),BODY,UNITS).unwrap();
        if w>work{at=format!("inverse {}",run.prep.as_ref().unwrap().turn_state())}
        caps.push((d.capacity_bytes,format!("inverse {}",run.prep.as_ref().unwrap().turn_state())));
        work=work.max(w);copy=copy.max(d.copy_bytes);depth=depth.max(d.depth);
        inverse_turns+=1;
        if matches!(run.invert_once(&source),RetainedCloneStep::Complete(_)){break}
        assert!(inverse_turns<1_000_000,"selection inverse stalled");
    }
    drain(run.prep().take_inverse());
    close_source(source);
    run.close();
    ((turns+inverse_turns,work,copy,depth),at,caps)
}

#[test]
fn selection_turn_quotes_do_not_depend_on_the_number_of_nodes_or_targets(){
    let mut wrong=Vec::new();
    for kind in ["drag","rotate","scale"]{
        let few=quotes(&selection(kind,0),crowded(2));
        let more_nodes=quotes(&selection(kind,0),crowded(200));
        let (few_targets,at_few,few_caps)=quoted(&selection(kind,0),crowded(2));
        let (mid,at_mid,mid_caps)=quoted(&selection(kind,200),crowded(2));
        let (many,at_many,many_caps)=quoted(&selection(kind,800),crowded(2));
        if more_nodes.0<=few.0{wrong.push(format!("{kind}: 200 nodes take no more turns than 2: {few:?} {more_nodes:?}"))}
        if (few.1,few.2,few.3)!=(more_nodes.1,more_nodes.2,more_nodes.3){wrong.push(format!("{kind}: the per-turn quote changes with 200 nodes: {few:?} {more_nodes:?}"))}
        if mid.0<=few_targets.0||many.0<=mid.0{wrong.push(format!("{kind}: more targets take no more turns: {few_targets:?} {mid:?} {many:?}"))}
        if (mid.1,mid.2,mid.3)!=(many.1,many.2,many.3){wrong.push(format!("{kind}: the per-turn work, copy or depth differs between 200 and 800 targets: {mid:?} {many:?}; max work at [{at_mid}] versus [{at_many}]"))}
        if few_targets.1>mid.1||few_targets.2>mid.2||few_targets.3>mid.3{wrong.push(format!("{kind}: 200 targets quote less than 2: {few_targets:?} {mid:?}; max work at [{at_few}] versus [{at_mid}]"))}
        if mid.2>BODY+few_targets.2{wrong.push(format!("{kind}: a turn copies more than one body of {BODY} bytes with 200 targets: {few_targets:?} {mid:?}"))}
        let constant=few_caps.iter().map(|c|c.0).max().unwrap_or(0);
        for (targets,caps) in [(200usize,&mid_caps),(800,&many_caps)]{
            let all=3+targets;
            let board=crowded(2);
            let cold=<Puzzle2dMutation as ColdMutation<Puzzle2dSnapshot>>::diff(&selection(kind,targets),&board);
            let missing=cold.messages().iter().find(|m|m.message.contains("not on this board")).expect("the cold selection warns about missing targets");
            let scratch=all*(1+2*std::mem::size_of::<usize>())+board.nodes.len()*(1+2*std::mem::size_of::<usize>())+board.target_regions.len()*(1+std::mem::size_of::<usize>());
            let spine=missing.target.len()*std::mem::size_of::<String>();
            let text=missing.message.len();
            let mut above:Vec<usize>=caps.iter().map(|c|c.0).filter(|c|*c>constant).collect();
            above.sort_unstable();
            let mut expected=vec![scratch,spine,text];
            expected.sort_unstable();
            if above!=expected{wrong.push(format!("{kind}: with {targets} targets the turns above {constant} bytes reserve {above:?}, expected exactly the selection scratch {scratch}, the message target list spine {spine} and the message text {text}: {}",caps.iter().filter(|c|c.0>constant).map(|c|format!("{} at [{}]",c.0,c.1)).collect::<Vec<_>>().join("; ")))}
        }
    }
    assert!(wrong.is_empty(),"selection quote law:\n{}",wrong.join("\n"));
}

fn handled(extra:usize)->Puzzle2dSnapshot{
    let mut base=strict_corpus()["base"].clone();
    let handles=base["nodes"][2]["handles"].as_array_mut().unwrap();
    for at in 0..extra{handles.push(serde_json::json!({"id":format!("h{at:05}"),"angle":0.1}))}
    handles.push(serde_json::json!({"id":"last","angle":0.2}));
    serde_json::from_value(base).unwrap()
}

#[test]
fn drift_turn_quotes_do_not_depend_on_the_number_of_handles(){
    let m:Puzzle2dMutation=serde_json::from_value(serde_json::json!({"mutation":"connectHandles","id":"e9","source":"a1","target":"last","edgeKind":null,"sourceTip":null,"targetTip":null,"tolerance":0.001,"index":null,"gap":0.0,"shift":0.0,"rise":0.0,"rotation":0.0,"turn":0.0,"tilt":0.0,"x":0.0,"y":0.0})).unwrap();
    let few=quotes(&m,handled(2));
    let many=quotes(&m,handled(200));
    assert!(many.0>few.0,"200 handles take no more turns than 2: {few:?} {many:?}");
    assert_eq!((few.1,few.2,few.3),(many.1,many.2,many.3),"the per-turn quote changes with 200 handles: {few:?} {many:?}");
}

#[test]
fn selection_total_turns_grow_at_most_two_and_a_half_times_per_doubling(){
    let mut wrong=Vec::new();
    for kind in ["drag","rotate","scale"]{
        let turns:Vec<usize>=[50,100,200,400].iter().map(|&extra|quotes(&selection(kind,extra),crowded(2)).0).collect();
        for pair in turns.windows(2){if pair[1]*2>pair[0]*5{wrong.push(format!("{kind}: {} turns grow beyond 2.5 times to {} when the targets double: {turns:?}",pair[0],pair[1]))}}
    }
    assert!(wrong.is_empty(),"selection turn growth law:\n{}",wrong.join("\n"));
}
