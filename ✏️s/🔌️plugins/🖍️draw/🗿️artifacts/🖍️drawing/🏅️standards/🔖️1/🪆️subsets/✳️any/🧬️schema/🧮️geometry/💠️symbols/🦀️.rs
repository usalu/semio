//! 💠️ The symbol reference graph: cycles, nesting depth, expanded size and definition order.
use std::collections::{BTreeMap, BTreeSet};

/// 🪆️ The deepest instance nesting a drawing may hold.
pub const SYMBOL_DEPTH_MAXIMUM: usize = 32;
/// 🧮️ The most nodes a drawing may hold once every instance is expanded.
pub const SYMBOL_EXPANDED_MAXIMUM: usize = 100_000;

/// 💠️ A definition, or the layer tree itself: its own node count and the symbols it instances, repeats included.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SymbolUse<'a> {
    pub id: &'a str,
    pub nodes: usize,
    pub instances: Vec<&'a str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolFault {
    Cycle,
    Missing,
    Depth,
    Nodes,
}

/// 📊️ Definition indices with every child before its users, the deepest nesting and the expanded size of the drawing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SymbolAnalysis {
    pub order: Vec<usize>,
    pub depth: usize,
    pub expanded: usize,
}

/// 🔎️ Walks every definition once, without recursion, and measures the layer tree `roots` against it.
pub fn analyse_symbols(symbols: &[SymbolUse<'_>], roots: &SymbolUse<'_>) -> Result<SymbolAnalysis, SymbolFault> {
    let known = symbols.iter().enumerate().map(|(index, symbol)| (symbol.id, index)).collect::<BTreeMap<_, _>>();
    let find = |id: &str| known.get(id).copied().ok_or(SymbolFault::Missing);
    let mut measured: Vec<Option<(usize, usize)>> = vec![None; symbols.len()];
    let mut open = vec![false; symbols.len()];
    let mut order = Vec::with_capacity(symbols.len());
    let measure = |measured: &[Option<(usize, usize)>], node: &SymbolUse<'_>| -> Result<(usize, usize), SymbolFault> {
        let (mut depth, mut expanded) = (0, node.nodes);
        for id in &node.instances {
            let (child_depth, child_expanded) = measured[find(id)?].ok_or(SymbolFault::Cycle)?;
            depth = depth.max(child_depth);
            expanded = expanded.saturating_add(child_expanded);
        }
        Ok((depth, expanded))
    };
    for start in 0..symbols.len() {
        let mut stack = vec![(start, 0)];
        while let Some((index, next)) = stack.pop() {
            if measured[index].is_some() {
                continue;
            }
            open[index] = true;
            if let Some(id) = symbols[index].instances.get(next) {
                let child = find(id)?;
                stack.push((index, next + 1));
                if measured[child].is_none() {
                    if open[child] {
                        return Err(SymbolFault::Cycle);
                    }
                    stack.push((child, 0));
                }
                continue;
            }
            let (depth, expanded) = measure(&measured, &symbols[index])?;
            if depth + 1 > SYMBOL_DEPTH_MAXIMUM {
                return Err(SymbolFault::Depth);
            }
            measured[index] = Some((depth + 1, expanded));
            order.push(index);
        }
    }
    let (depth, expanded) = measure(&measured, roots)?;
    if expanded > SYMBOL_EXPANDED_MAXIMUM {
        return Err(SymbolFault::Nodes);
    }
    Ok(SymbolAnalysis { order, depth, expanded })
}

/// 🔁️ Whether placing an instance of `target` inside the definition `container` would close a cycle.
pub fn symbol_would_cycle(symbols: &[SymbolUse<'_>], container: &str, target: &str) -> bool {
    let known = symbols.iter().map(|symbol| (symbol.id, symbol)).collect::<BTreeMap<_, _>>();
    let mut seen = BTreeSet::new();
    let mut stack = vec![target];
    while let Some(id) = stack.pop() {
        if id == container {
            return true;
        }
        if seen.insert(id) {
            stack.extend(known.get(id).into_iter().flat_map(|symbol| symbol.instances.iter().copied()));
        }
    }
    false
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
