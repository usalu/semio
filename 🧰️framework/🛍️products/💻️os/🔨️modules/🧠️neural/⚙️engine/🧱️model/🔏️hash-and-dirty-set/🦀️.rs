//! 🔏️ Hash and dirty set: the neuron and subtree hashing and the dirty-set propagation.
//!
//! Holds the `🔖️Cache`, `🔖️DirtyPropagation` regions of the module; the root re-exports its items.

use super::*;
use std::hash::Hash;
use semio_framework_value_ordered::ordered::SharedOwner;

// #region 🔖️Cache
fn hash_str<H: Hasher>(hasher: &mut H, value: &str) {
    value.hash(hasher);
}

fn hash_atom<H: Hasher>(hasher: &mut H, atom: &Atom) {
    match atom {
        Atom::Null => 0u8.hash(hasher),
        Atom::Boolean(value) => value.hash(hasher),
        Atom::Integer(value) => value.hash(hasher),
        Atom::Decimal(value) => value.to_bits().hash(hasher),
        Atom::String(value) => hash_str(hasher, value),
    }
}

fn hash_value<H: Hasher>(hasher: &mut H, value: &Value) {
    match value {
        Value::Atom(atom) => hash_atom(hasher, atom),
        Value::Dictionary(dict) => {
            0u8.hash(hasher);
            hash_dictionary(hasher, dict);
        }
    }
}

fn hash_dictionary<H: Hasher>(hasher: &mut H, dictionary: &Dictionary) {
    for (key, value) in &dictionary.pairs {
        hash_str(hasher, key);
        hash_value(hasher, value);
    }
}

/// 🔑️ Content-addressable cache key from operator kind and resolved input dictionary.
pub fn node_hash(kind: &str, input: &Dictionary) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    hash_str(&mut hasher, kind);
    hash_dictionary(&mut hasher, input);
    hasher.finish()
}
// #endregion 🔖️Cache
// #region 🔖️DirtyPropagation
fn hash_neuron_key<H: Hasher>(hasher: &mut H, neuron: &Neuron) {
    hash_str(hasher, &neuron.kind);
    hash_dictionary(hasher, &neuron.params);
    if let Some(sub_tree) = neuron.tree.as_deref() {
        1u8.hash(hasher);
        hash_subtree(hasher, sub_tree);
    } else {
        0u8.hash(hasher);
    }
}

fn hash_subtree<H: Hasher>(hasher: &mut H, tree: &Tree) {
    let mut neurons: Vec<&Neuron> = tree.neurons.iter().collect();
    neurons.sort_by(|a, b| a.id.cmp(&b.id));
    for neuron in neurons {
        hash_str(hasher, &neuron.id);
        hash_neuron_key(hasher, neuron);
    }
    let mut synapses: Vec<&Synapse> = tree.synapses.iter().collect();
    synapses.sort_by(|a, b| (&a.from, &a.from_port, &a.to, &a.to_port).cmp(&(&b.from, &b.from_port, &b.to, &b.to_port)));
    for syn in synapses {
        hash_str(hasher, &syn.from);
        hash_str(hasher, &syn.from_port);
        hash_str(hasher, &syn.to);
        hash_str(hasher, &syn.to_port);
    }
}

fn neuron_key_hash(neuron: &Neuron) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    hash_neuron_key(&mut hasher, neuron);
    hasher.finish()
}

fn incoming_edges<'a>(tree: &'a Tree) -> HashMap<&'a str, Vec<&'a Synapse>> {
    let mut incoming: HashMap<&str, Vec<&Synapse>> = HashMap::new();
    for syn in &tree.synapses {
        incoming.entry(syn.to.as_str()).or_default().push(syn);
    }
    incoming
}

fn incoming_edges_signature(incoming: &mut HashMap<&str, Vec<&Synapse>>, neuron_id: &str) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    if let Some(wires) = incoming.get_mut(neuron_id) {
        wires.sort_by(|a, b| (&a.from, &a.from_port, &a.to_port).cmp(&(&b.from, &b.from_port, &b.to_port)));
        for syn in wires {
            hash_str(&mut hasher, &syn.from);
            hash_str(&mut hasher, &syn.from_port);
            hash_str(&mut hasher, &syn.to_port);
        }
    }
    hasher.finish()
}

/// 📸️ Retains the exact original tree and seed source allocations of an evaluation.
#[derive(Clone, Debug)]
pub struct TreeSnapshot {
    pub(crate) tree: SharedOwner<Tree>,
    pub(crate) seeds: SharedOwner<HistoryFoldIndex<String,Dictionary>>,
}
impl PartialEq for TreeSnapshot{fn eq(&self,other:&Self)->bool{*self.tree==*other.tree&&*self.seeds==*other.seeds}}
impl Default for TreeSnapshot{fn default()->Self{Self{tree:SharedOwner::from_cold(Tree::default()),seeds:SharedOwner::from_cold(HistoryFoldIndex::new())}}}
impl TreeSnapshot {
    /// 🧊️ Captures synchronous diagnostic inputs within their existing cold caller scope.
    pub fn capture(tree:&Tree,seeds:&HashMap<String,Dictionary>)->Self{Self{tree:SharedOwner::from_cold(tree.clone()),seeds:SharedOwner::from_cold(seeds.iter().map(|(key,value)|(key.clone(),value.clone())).collect())}}
    /// 🔗️ Moves the exact preborn immutable sources under the original admitted handoff.
    pub fn capture_retained(tree:SharedOwner<Tree>,seeds:SharedOwner<HistoryFoldIndex<String,Dictionary>>,grant:RetainedCloneGrant)->Result<(Self,RetainedCloneProgress),(ValueError,SharedOwner<Tree>,SharedOwner<HistoryFoldIndex<String,Dictionary>>)>{
        if grant.maximum_items==0{return Err((ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original snapshot handoff requires admitted item"),tree,seeds))}
        if grant.maximum_depth==0{return Err((ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit,"original snapshot handoff requires admitted depth"),tree,seeds))}
        Ok((Self{tree,seeds},RetainedCloneProgress{copied_items:1,..Default::default()}))
    }
    /// 🔗️ Leases the captured tree, so a later evaluation can compare its definitions.
    pub fn tree_lease(&self) -> SharedOwner<Tree> {
        self.tree.alias()
    }

    pub fn tree_source(&self)->&Tree{&self.tree}
    pub fn seed_source(&self)->&HistoryFoldIndex<String,Dictionary>{&self.seeds}
}
/// 📞️ Whether `neuron` is a call or holds one, so that it depends on definitions no wire leads to.
fn calls_a_function(neuron: &Neuron) -> bool {
    neuron.kind == CALL_KIND || neuron.tree.as_deref().is_some_and(|body| body.neurons.iter().any(calls_a_function))
}

/// 🧭️ Diagnoses original structural, wiring, seed, removal, and downstream changes synchronously, in one pass over both trees.
pub fn compute_dirty_set(previous:Option<&TreeSnapshot>,current:&TreeSnapshot)->HashSet<String>{
    let Some(previous)=previous else{return current.tree.neurons.iter().map(|node|node.id.clone()).collect()};
    let mut originals:HashMap<&str,&Neuron>=HashMap::new();
    for node in &previous.tree.neurons{originals.entry(node.id.as_str()).or_insert(node);}
    let present:HashSet<&str>=current.tree.neurons.iter().map(|node|node.id.as_str()).collect();
    let mut before=incoming_edges(&previous.tree);
    let mut after=incoming_edges(&current.tree);
    let mut outgoing:HashMap<&str,Vec<&str>>=HashMap::new();
    for edge in &current.tree.synapses{if present.contains(edge.to.as_str()){outgoing.entry(edge.from.as_str()).or_default().push(edge.to.as_str());}}
    let mut direct:Vec<&str>=Vec::new();
    for node in &current.tree.neurons{
        let id=node.id.as_str();
        let changed=originals.get(id).is_none_or(|old|neuron_key_hash(old)!=neuron_key_hash(node)||incoming_edges_signature(&mut before,id)!=incoming_edges_signature(&mut after,id));
        if changed||previous.seed_source().get(&node.id)!=current.seed_source().get(&node.id){direct.push(id);}
    }
    for edge in &previous.tree.synapses{if originals.contains_key(edge.from.as_str())&&!present.contains(edge.from.as_str())&&present.contains(edge.to.as_str()){direct.push(edge.to.as_str());}}
    let redefined=current.tree.neurons.iter().any(|node|node.tree.is_some()&&originals.get(node.id.as_str()).is_none_or(|old|neuron_key_hash(old)!=neuron_key_hash(node)))||previous.tree.neurons.iter().any(|node|node.tree.is_some()&&!present.contains(node.id.as_str()));
    if redefined{direct.extend(current.tree.neurons.iter().filter(|node|calls_a_function(node)).map(|node|node.id.as_str()));}
    let mut dirty:HashSet<&str>=HashSet::new();
    let mut queue:VecDeque<&str>=direct.into_iter().collect();
    while let Some(id)=queue.pop_front(){if !dirty.insert(id){continue}for &to in outgoing.get(id).into_iter().flatten(){if !dirty.contains(to){queue.push_back(to);}}}
    dirty.into_iter().map(str::to_string).collect()
}
// #endregion 🔖️DirtyPropagation
