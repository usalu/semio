use semio_framework_hash::{hex_lower, Sha256};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

#[path = "🏃️worker/🦀️.rs"]
pub mod worker;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🔣️.json")).expect("dependency owner port schema"));

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    version: u8,
    scopes: Vec<DeclaredScope>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DeclaredScope {
    manifest: String,
    packages: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Owners {
    version: u8,
    purpose: &'static str,
    authority: bool,
    scopes: Vec<Scope>,
    sources: Vec<Source>,
    sha256: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Scope {
    scope: String,
    manifest: String,
    members: Vec<Member>,
    owners: Vec<String>,
    relation_sha256: String,
}

#[derive(Serialize)]
struct Member {
    path: String,
    member: String,
    slot: usize,
}

#[derive(Serialize)]
struct Membership {
    scope: String,
    slot: Option<usize>,
}

#[derive(Serialize)]
struct Source {
    path: String,
    owner: String,
    slot: Option<usize>,
    memberships: Vec<Membership>,
}

#[derive(Serialize)]
struct Reply {
    owners: Owners,
    requirements: Vec<Vec<String>>,
}

fn bound(table: &str, key: &str) -> usize {
    SCHEMA["definitions"][table]["const"][key].as_u64().expect("dependency owner bound") as usize
}

fn canonical(path: &str, limit: usize) -> bool {
    if path.encode_utf16().count() > limit || path.contains(['\0', '\\']) || path.starts_with('/') {
        return false;
    }
    matches!(path, "." | "./")
        || path.strip_suffix('/').unwrap_or(path).split('/').all(|part| !matches!(part, "" | "." | ".."))
}

fn relative(owner: &str, path: &str) -> String {
    fn parts(path: &str) -> Vec<&str> {
        if matches!(path, "." | "./") { Vec::new() } else { path.split_terminator('/').collect() }
    }
    let left = parts(owner);
    let right = parts(path);
    let same = left.iter().zip(&right).take_while(|(a, b)| a == b).count();
    std::iter::repeat_n("..", left.len() - same).chain(right[same..].iter().copied()).collect::<Vec<_>>().join("/")
}

fn scopes_of(input: Input, check: &impl Fn() -> bool) -> Result<Vec<Scope>, &'static str> {
    if input.version != 1 || input.scopes.len() > bound("SourceOwnerProtocol", "maximumScopes") {
        return Err("Bounded current Source owner input required");
    }
    let limit = bound("Port", "maximumPathUnits");
    let max_members = bound("Port", "maximumScopePackages");
    let max_total = bound("SourceOwnerProtocol", "maximumMemberships");
    let mut scopes = BTreeMap::new();
    let mut total = 0;
    for row in input.scopes {
        checkpoint(check)?;
        let manifest = row.manifest.trim_end_matches('/');
        if !canonical(&row.manifest, limit) || manifest.rsplit('/').next() != Some("package.json") {
            return Err("Canonical declared Source scope required");
        }
        let scope = manifest.rsplit_once('/').map_or(".", |(parent, _)| parent).to_owned();
        if scopes.contains_key(&scope) {
            return Err("Disjoint declared Source scopes required");
        }
        total += row.packages.len() + 1;
        if row.packages.len() > max_members || total > max_total {
            return Err("Source membership capacity exceeded");
        }
        let mut paths = BTreeSet::new();
        let mut members = Vec::with_capacity(row.packages.len());
        for path in row.packages {
            checkpoint(check)?;
            if !canonical(&path, limit) || path == scope || !paths.insert(path.clone()) {
                return Err("Disjoint canonical local Source members required");
            }
            let member = relative(&scope, &path);
            if member.encode_utf16().count() > limit {
                return Err("Source owner relative member path capacity exceeded");
            }
            members.push(Member { path, member, slot: 0 });
        }
        members.sort_by(|a, b| a.member.cmp(&b.member));
        for (index, member) in members.iter_mut().enumerate() {
            member.slot = index;
        }
        scopes.insert(scope.clone(), Scope { scope, manifest: row.manifest, members, owners: Vec::new(), relation_sha256: String::new() });
    }
    if !scopes.contains_key(".") {
        return Err("Complete ALL Source scope root required");
    }
    Ok(scopes.into_values().collect())
}

fn sources_of(scopes: &[Scope], check: &impl Fn() -> bool) -> Result<Vec<Source>, &'static str> {
    let names: BTreeSet<&str> = scopes.iter().map(|row| row.scope.as_str()).collect();
    let mut memberships: BTreeMap<&str, Vec<Membership>> = BTreeMap::new();
    let maximum = bound("SourceOwnerProtocol", "maximumSources");
    for scope in scopes {
        for (path, slot) in std::iter::once((scope.scope.as_str(), None)).chain(scope.members.iter().map(|member| (member.path.as_str(), Some(member.slot)))) {
            checkpoint(check)?;
            memberships.entry(path).or_default().push(Membership { scope: scope.scope.clone(), slot });
            if memberships.len() > maximum {
                return Err("Source owner endpoint capacity exceeded");
            }
        }
    }
    memberships.into_iter().map(|(path, memberships)| {
        checkpoint(check)?;
        let mut owner = path;
        while !names.contains(owner) {
            owner = owner.rsplit_once('/').map_or(".", |(parent, _)| parent);
        }
        let source = memberships.iter().find(|row| row.scope == owner).ok_or("Deepest Source owner must actually admit package")?;
        Ok(Source { path: path.into(), owner: owner.into(), slot: source.slot, memberships })
    }).collect()
}

fn hash(value: impl Serialize) -> Result<String, &'static str> {
    let json = serde_json::to_vec(&value).map_err(|_| "Canonical Source owner JSON required")?;
    Ok(hex_lower(&Sha256::digest(&json)))
}

fn project(input: Input, check: &impl Fn() -> bool) -> Result<Reply, &'static str> {
    let mut scopes = scopes_of(input, check)?;
    let sources = sources_of(&scopes, check)?;
    let by_path: BTreeMap<&str, &Source> = sources.iter().map(|source| (source.path.as_str(), source)).collect();
    let mut by_owner: BTreeMap<&str, Vec<(&str, Option<usize>)>> = BTreeMap::new();
    for source in &sources {
        by_owner.entry(&source.owner).or_default().push((&source.path, source.slot));
    }
    let tag = SCHEMA["definitions"]["SourceOwnerProtocol"]["const"]["identityTag"].as_str().expect("dependency owner identity tag");
    for scope in &mut scopes {
        checkpoint(check)?;
        let local = std::iter::once((scope.scope.as_str(), ".", None))
            .chain(scope.members.iter().map(|m| (m.path.as_str(), m.member.as_str(), Some(m.slot))))
            .map(|(path, member, slot)| {
                let source = by_path[path];
                (path, member, slot, source.owner.as_str(), source.slot)
            }).collect::<Vec<_>>();
        scope.relation_sha256 = hash((tag, &scope.scope, &local, &by_owner[scope.scope.as_str()]))?;
        scope.owners = local.iter().map(|row| row.3).chain(std::iter::once(".")).filter(|owner| *owner != scope.scope)
            .collect::<BTreeSet<_>>().into_iter().map(str::to_owned).collect();
    }
    let index: BTreeMap<&str, usize> = scopes.iter().enumerate().map(|(index, scope)| (scope.scope.as_str(), index)).collect();
    let mut reach: Vec<u64> = scopes.iter().enumerate().map(|(from, scope)| {
        scope.owners.iter().fold(1_u64 << from, |bits, owner| bits | 1_u64 << index[owner.as_str()])
    }).collect();
    for pivot in 0..scopes.len() {
        checkpoint(check)?;
        let targets = reach[pivot];
        for row in &mut reach {
            if *row & (1_u64 << pivot) != 0 {
                *row |= targets;
            }
        }
    }
    let requirements = reach.into_iter().map(|bits| scopes.iter().enumerate().filter(|(index, _)| bits & (1_u64 << index) != 0)
        .map(|(_, row)| row.scope.clone()).collect()).collect();
    let sha256 = hash((tag, &scopes, &sources))?;
    let owners = Owners { version: 1, purpose: "current-dependency-source-owners", authority: false, sha256, scopes, sources };
    if serde_json::to_vec(&owners).map_or(true, |v| v.len() > bound("SourceOwnerProtocol", "maximumBytes")) {
        return Err("Source owner metadata byte capacity exceeded");
    }
    checkpoint(check)?;
    Ok(Reply { owners, requirements })
}

fn checkpoint(check: &impl Fn() -> bool) -> Result<(), &'static str> {
    if check() { Err("dependency ownership planning cancelled") } else { Ok(()) }
}
