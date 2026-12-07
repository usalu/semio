//! 🌿️ Resolves the session a scheduled command and its children will share.
use super::{address_parts,attach,client_environment,derive,now,number,open,policy,registry,system_ancestry,text,worktree,Environment,Path,PathBuf,SpawnCommand,Value};
use serde_json::json;
use std::{collections::BTreeMap,io,path::Component,sync::{LazyLock,Mutex}};

/// 🪪️ The scheduling identity and the one inherited session binding.
#[derive(Clone,Debug,Eq,PartialEq)]
pub struct ScheduledSession {
    pub agent_id:String,
    pub address:String,
    pub weight:u64,
}

impl ScheduledSession {
    pub fn child_environment(&self)->(&'static str,&str) { (session_variable(),&self.address) }

    fn from_session(session:&Value)->io::Result<Self> {
        let address=format!("{}.{}",text(&session["worktree"]),text(&session["id"]));
        let agent_id=text(&session["agent"]["id"]);
        let weight=number(&session["budget"]["weight"]);
        let bounds=&policy()["resources"]["weight"];
        if address_parts(&address).is_none() || agent_id.is_empty() || !(number(&bounds["minimum"])..=number(&bounds["maximum"])).contains(&weight) {
            return Err(io::Error::new(io::ErrorKind::InvalidData,"scheduled identity"));
        }
        Ok(Self {agent_id:agent_id.into(),address,weight})
    }
}

fn session_variable()->&'static str { text(&policy()["environment"]["session"]) }

fn discover(cwd:&Path,exists:&dyn Fn(&Path)->bool)->io::Result<Option<PathBuf>> {
    let path=std::path::absolute(cwd)?;
    let mut resolved=PathBuf::new();
    for component in path.components() {
        if component==Component::ParentDir { resolved.pop(); } else { resolved.push(component); }
    }
    let(mut both,mut git,mut marker)=(None,None,None);
    for directory in resolved.ancestors().filter(|path|path.is_absolute()) {
        let marked=exists(&directory.join(".🧬semio"));
        let vcs=exists(&directory.join(".git"));
        if marked&&vcs { both=Some(directory); }
        if vcs&&git.is_none() { git=Some(directory); }
        if marked&&marker.is_none() { marker=Some(directory); }
    }
    Ok(both.or(git).or(marker).map(Path::to_owned))
}

#[derive(Eq,Ord,PartialEq,PartialOrd)]
struct Key { registry:PathBuf, worktree:String, inherited:Option<String>, client:String }
static CACHE:LazyLock<Mutex<BTreeMap<Key,ScheduledSession>>>=LazyLock::new(||Mutex::new(BTreeMap::new()));

fn cached(key:&Key)->Option<ScheduledSession> { CACHE.lock().expect("scheduled session cache").get(key).cloned() }
fn remember(key:Key,session:ScheduledSession)->ScheduledSession {
    CACHE.lock().expect("scheduled session cache").entry(key).or_insert(session).clone()
}

/// 📍️ Attaches an inherited address or opens the normal cwd and client-derived session.
pub fn scheduled_session(cwd:&Path,env:Environment<'_>,spawn_command:SpawnCommand)->io::Result<ScheduledSession>{
    let registry=registry(env);
    let inherited=env(session_variable());
    let picked=client_environment(env);
    let clients=picked.to_string();
    let key=|worktree:&str|Key {registry:registry.clone(),worktree:worktree.into(),inherited:inherited.clone(),client:clients.clone()};
    let at=now();
    if let Some((tree,address))=inherited.as_deref().and_then(|address|address_parts(address).map(|(tree,_)|(tree,address))) {
        let key=key(tree);
        if let Some(session)=cached(&key) { return Ok(session); }
        if let Some(session)=attach(&registry,address,at,env(text(&policy()["identity"]["agentEnvironment"])).as_deref()) { return Ok(remember(key,ScheduledSession::from_session(&session)?)); }
    }
    let tree=discover(cwd,&Path::exists)?.as_deref().map_or_else(||"0".repeat(number(&policy()["store"]["worktreeCharacters"]) as usize),worktree);
    let key=key(&tree);
    if let Some(session)=cached(&key) { return Ok(session); }
    let ancestry=if picked.as_object().is_some_and(|values|!values.is_empty()) { Vec::new() } else { system_ancestry(spawn_command) };
    let (mut derived,anchor)=derive(&json!({"environment":picked,"ancestry":ancestry}))
        .map_err(|detail|io::Error::new(io::ErrorKind::InvalidData,detail))?;
    let session=open(&registry,&tree,derived.clone(),anchor.clone(),None,at).unwrap_or_else(|_|{
        derived["worktree"]=tree.into();
        derived["openedAtMs"]=at.into();
        derived["anchors"]=json!(anchor.into_iter().collect::<Vec<_>>());
        derived
    });
    Ok(remember(key,ScheduledSession::from_session(&session)?))
}

#[cfg(test)]
#[path="🧪️tests/discovery.rs"]
mod tests;
