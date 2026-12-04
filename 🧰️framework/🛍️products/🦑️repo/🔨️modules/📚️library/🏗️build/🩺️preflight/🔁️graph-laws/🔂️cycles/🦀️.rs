//! 🔂️ Finds the canonical shortest cycle of each strongly connected component of declared tasks.

use serde::Serialize;
use std::io;

pub(super) struct Input { pub nodes: usize, pub edges: Vec<[usize;2]> }

#[derive(Debug, PartialEq, Serialize)]
pub(super) struct Cycle { pub component: Vec<usize>, pub edges: Vec<usize> }

fn cancelled() -> io::Error { io::Error::new(io::ErrorKind::Interrupted,"preflight graph law cancelled") }

fn components(input: &Input, out: &[Vec<usize>], incoming: &[Vec<usize>], check: &dyn Fn() -> bool) -> io::Result<Vec<Vec<usize>>> {
    let mut seen = vec![false;input.nodes];
    let mut order = Vec::with_capacity(input.nodes);
    let mut stack = Vec::new();
    for root in 0..input.nodes {
        if seen[root] { continue; }
        seen[root] = true;
        stack.push((root,0));
        while let Some((node,cursor)) = stack.last_mut() {
            if check() { return Err(cancelled()); }
            match out[*node].get(*cursor) {
                Some(&edge) => {
                    *cursor += 1;
                    let next = input.edges[edge][1];
                    if !seen[next] { seen[next] = true; stack.push((next,0)); }
                }
                None => order.push(stack.pop().expect("visited graph task").0),
            }
        }
    }
    seen.fill(false);
    let mut result = Vec::new();
    for root in order.into_iter().rev() {
        if seen[root] { continue; }
        let mut pending = vec![root];
        let mut component = Vec::new();
        seen[root] = true;
        while let Some(node) = pending.pop() {
            if check() { return Err(cancelled()); }
            component.push(node);
            for &prior in &incoming[node] {
                if !seen[prior] { seen[prior] = true; pending.push(prior); }
            }
        }
        if component.len() > 1 || out[root].iter().any(|edge| input.edges[*edge][1] == root) {
            component.sort_unstable();
            result.push(component);
        }
    }
    result.sort_unstable_by_key(|row| row[0]);
    Ok(result)
}

fn shortest(input: &Input, component: &[usize], out: &[Vec<usize>], check: &dyn Fn() -> bool) -> io::Result<Vec<usize>> {
    let mut choices = Vec::with_capacity(component.len());
    for &node in component {
        choices.push(out[node].iter().copied().filter_map(|edge|
            component.binary_search(&input.edges[edge][1]).ok().map(|to| (to,edge))).collect::<Vec<_>>());
    }
    if choices.iter().all(|row| row.len() == 1) {
        let mut path = Vec::with_capacity(component.len());
        let mut at = 0;
        while path.len() < component.len() {
            if check() { return Err(cancelled()); }
            let (to,edge) = choices[at][0];
            path.push(edge);
            at = to;
        }
        return Ok(path);
    }
    let mut best = Vec::new();
    let mut parent = vec![None;component.len()];
    let mut pending = Vec::new();
    for start in 0..component.len() {
        if best.len() == 1 { break; }
        parent.fill(None);
        pending.clear();
        pending.push((start,0));
        let mut index = 0;
        'search: while let Some(&(node,depth)) = pending.get(index) {
            if check() { return Err(cancelled()); }
            index += 1;
            if !best.is_empty() && depth + 1 >= best.len() { break; }
            for &(to,edge) in &choices[node] {
                if to == start {
                    let mut path=vec![edge];
                    let mut at=node;
                    while at!=start {
                        let (prior, incoming)=parent[at].expect("visited cycle path");
                        path.push(incoming);
                        at=prior;
                    }
                    path.reverse();
                    best=path;
                    break 'search;
                }
                if parent[to].is_none() {
                    parent[to]=Some((node,edge));
                    pending.push((to,depth+1));
                }
            }
        }
    }
    Ok(best)
}

pub(super) fn find(input: Input, check: &dyn Fn() -> bool) -> io::Result<Vec<Cycle>> {
    let mut out = vec![Vec::new();input.nodes];
    let mut incoming = vec![Vec::new();input.nodes];
    for (index,&[from,to]) in input.edges.iter().enumerate() {
        if check() { return Err(cancelled()); }
        if from>=input.nodes || to>=input.nodes { return Err(io::Error::other("preflight graph edge is outside its task table")); }
        out[from].push(index);
        incoming[to].push(from);
    }
    for row in &mut out {
        row.sort_by_key(|&edge| input.edges[edge][1]);
    }
    components(&input,&out,&incoming,check)?.into_iter().map(|component| {
        let edges=shortest(&input,&component,&out,check)?;
        Ok(Cycle { component,edges })
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn authored_edges_give_each_expected_component_and_cycle_length() {
        let corpus: serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
        for row in corpus["cases"].as_array().unwrap() {
            let declarations:Vec<_>=row["expected"]["edges"].as_array().unwrap().iter().map(|edge| {
                let mut fields=edge.as_str().unwrap().split('|');
                [fields.next().unwrap(),fields.next().unwrap()]
            }).collect();
            let nodes:Vec<_>=declarations.iter().flatten().copied().collect::<BTreeSet<_>>().into_iter().collect();
            let edges:Vec<_>=declarations.iter().map(|row|row.map(|name|nodes.binary_search(&name).unwrap())).collect();
            let observed=find(Input{nodes:nodes.len(),edges:edges.clone()},&||false).unwrap();
            let report:Vec<_>=observed.iter().map(|cycle| {
                for (index,&edge) in cycle.edges.iter().enumerate() {
                    assert_eq!(edges[edge][1],edges[cycle.edges[(index+1)%cycle.edges.len()]][0]);
                }
                serde_json::json!({"component":cycle.component.iter().map(|&at|nodes[at]).collect::<Vec<_>>(),"length":cycle.edges.len()})
            }).collect();
            assert_eq!(serde_json::Value::Array(report), row["expected"]["cycles"], "{}",row["id"]);
        }
    }

    #[test]
    fn long_chains_and_rings_do_not_recurse_and_cancellation_interrupts_the_scan() {
        let nodes=50_000;
        let mut edges:Vec<_>=(1..nodes).map(|to|[to-1,to]).collect();
        assert!(find(Input{nodes,edges:edges.clone()},&||false).unwrap().is_empty());
        edges.push([nodes-1,0]);
        let ring=find(Input{nodes,edges:edges.clone()},&||false).unwrap();
        assert_eq!(ring[0].edges,(0..nodes).collect::<Vec<_>>());
        let calls=std::cell::Cell::new(0);
        let interrupted=find(Input{nodes,edges},&|| {calls.set(calls.get()+1);calls.get()>1024}).unwrap_err();
        assert_eq!(interrupted.kind(),io::ErrorKind::Interrupted);
        assert!(find(Input{nodes:1,edges:vec![[0,1]]},&||false).is_err());
    }
}
