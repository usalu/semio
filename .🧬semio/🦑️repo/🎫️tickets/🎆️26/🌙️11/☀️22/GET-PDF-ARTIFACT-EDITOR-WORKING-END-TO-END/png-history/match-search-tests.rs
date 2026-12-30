const WINDOW: usize = 32768;
const MAX_CHAIN: usize = 128;
const MAX_MATCH: usize = 258;
include!("match-search.rs");

fn baseline(position:usize, end:usize, mut candidate:u32, previous:&[u32], tags:&[u32],
    read: impl Fn(usize)->u8) -> (usize,usize) {
    let floor = position.saturating_sub(WINDOW - 1);
    let limit = (end - position).min(MAX_MATCH);
    let mut best = (0,0);
    for _ in 0..MAX_CHAIN {
        let start = candidate as usize;
        if candidate == u32::MAX || start < floor || start >= position { break; }
        let slot = start & (WINDOW - 1);
        if tags[slot] != candidate { break; }
        let length = (0..limit).take_while(|&i|read(start+i)==read(position+i)).count();
        if length > best.0 {
            best = (length, position-start);
            if length == limit { break; }
        }
        candidate = previous[slot];
    }
    best
}

fn next_table(candidates:&[u32]) -> (Vec<u32>,Vec<u32>) {
    let mut predecessor = vec![u32::MAX;WINDOW];
    let mut tags = vec![u32::MAX;WINDOW];
    for (i,&candidate) in candidates.iter().enumerate() {
        let slot = candidate as usize & (WINDOW-1);
        predecessor[slot] = candidates.get(i+1).copied().unwrap_or(u32::MAX);
        tags[slot] = candidate;
    }
    (predecessor,tags)
}

fn check(position:usize, end:usize, candidate:u32, previous:&[u32], tags:&[u32],
    read:impl Fn(usize)->u8, expected:(usize,usize)) {
    assert_eq!(baseline(position,end,candidate,previous,tags,&read),expected);
    for budget in [1,2,7,32,517] {
        let mut search = MatchSearch::new(position,end,candidate);
        assert_eq!(search.advance(0,previous,tags,&read),(0,None));
        for turn in 0..40_000 {
            let mut reads=0;
            let (spent,answer) = search.advance(budget,previous,tags,|at|{reads+=1;read(at)});
            assert!((1..=budget).contains(&spent) && reads<=spent*2);
            if let Some(answer)=answer {
                assert_eq!(answer,expected);
                assert_eq!(search.advance(8,previous,tags,&read),(0,Some(expected)));
                break;
            }
            assert!(turn<39_999);
        }
    }
}

#[test]
fn full_chain_can_yield_inside_a_long_comparison() {
    let position=32_768;
    let candidates:Vec<u32>=(0..128).rev().map(|n|n*256+1).collect();
    let (previous,tags)=next_table(&candidates);
    let mut data=vec![b'B';position+300];
    data[position..position+201].fill(b'A');
    data[position+201]=b'Z';
    for &candidate in &candidates {let start=candidate as usize;data[start..start+201].fill(b'A');}
    check(position,data.len(),candidates[0],&previous,&tags,|at|data[at],(201,255));
}

#[test]
fn stale_and_outside_window_preserve_literal_result() {
    let position=40_000;
    let candidate=(position-12) as u32;
    let (previous,mut tags)=next_table(&[candidate]);
    let below=(position-WINDOW) as u32;
    let (below_previous,below_tags)=next_table(&[below]);
    check(position,position+7,below,&below_previous,&below_tags,|_|b'x',(0,0));
    tags[candidate as usize & (WINDOW-1)] = 1;
    check(position,position+7,candidate,&previous,&tags,|_|b'x',(0,0));
}

#[test]
fn newest_tie_and_extent_near_maximum() {
    let position=u32::MAX as usize-10;
    let candidate=(position-20) as u32;
    let (previous,tags)=next_table(&[candidate,candidate-20]);
    check(position,position+8,candidate,&previous,&tags,|at| if at==position+6 {b'b'} else {b'a'},(6,20));
    check(position,position+6,candidate,&previous,&tags,|_|b'a',(6,20));
}
