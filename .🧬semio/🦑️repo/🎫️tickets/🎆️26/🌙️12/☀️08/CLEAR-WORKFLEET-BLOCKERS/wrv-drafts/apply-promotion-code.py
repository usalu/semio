"""WRV round 8 part 2: TS entry + Rust twin code and tests of the promotion marker. Idempotent."""
R="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/"
N=R+"🔄️native/";PUB=N+"📤️publication/🦀️.rs";PUBT=N+"📤️publication/🧪️tests/🦀️.rs";NAT=N+"🦀️.rs"
J=R+"🥾️entry/🟨️.mjs";T=R+"🥾️entry/🧪️tests/🟦️.ts"
def edit(p,old,new,marker=None,count=1):
    s=open(p,encoding="utf-8").read()
    if (marker or new) in s: return
    assert s.count(old)==count,(p,old[:70],s.count(old))
    open(p,"w",encoding="utf-8").write(s.replace(old,new))
# ---- TS tests first
edit(T,'import {gateCompanionsV1,','import {nativePromotionProofV1,nativePromotionHoldsV1,promoteNativeV1,gateCompanionsV1,','import {nativePromotionProofV1,')
edit(T,' for(const row of nativeFixture.hold)expect(nativeUpgradeHoldV1(row),row.name).toBe(row.expect);\n});',''' for(const row of nativeFixture.hold)expect(nativeUpgradeHoldV1(row),row.name).toBe(row.expect);
 for(const row of nativeFixture.proof)expect(nativePromotionProofV1(row),row.name).toBe(row.proof);
 for(const row of nativeFixture.promotion)expect(nativePromotionHoldsV1(row.record,row.marker),row.name).toBe(row.holds);
});

test("a promotion is written once by a landed flight into the record directory, only then a daemon adopts the record, and a newer record without a promotion is ignored",async()=>{
 const box=sandbox("promotion",{store:true}),limits={...limitsV1({}),gateMs:20_000},environment=cleanEnvironment(),file=join(box.entry,"native","repo"),source=join(box.base,"binary"),target=nativeTarget();
 const sources="b".repeat(64),next="c".repeat(64),old=reporting(null,join(box.base,"calls.txt"),"# old"),first=reporting(sources,join(box.base,"calls.txt"),"# first"),second=reporting(next,join(box.base,"calls.txt"),"# second");
 writeFileSync(source,old);
 expect((await stageNativeV1(box.entry,source,environment,limits)).action).toBe("staged");
 const installedAt=Math.floor(statSync(file).mtimeMs);
 writeFileSync(source,first);expect(publishNativeV1(box.store,source,{sourceDigest:sources,publisher:"g1-m01",nowMs:installedAt+10_000})).toBe(true);
 expect(await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,installedAt+20_000),"an unpromoted record is never adopted").toEqual({action:"none",digest:null});
 expect(promoteNativeV1(box.store,{flight:"flight-86",nowMs:installedAt+30_000})).toEqual({promoted:true,already:false,target,sha256:sha(first)});
 expect(promoteNativeV1(box.store,{flight:"flight-86",nowMs:installedAt+31_000}).already).toBe(true);
 writeFileSync(source,second);expect(publishNativeV1(box.store,source,{sourceDigest:next,publisher:"g1-m01",nowMs:installedAt+40_000})).toBe(true);
 const staged=await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,installedAt+50_000);
 expect(staged.action,"the newer unpromoted record waits, the promoted one is adopted").toBe("staged");expect(staged.digest).toBe(sha(first));
 expect(await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,installedAt+60_000)).toEqual({action:"current",digest:null});
 expect(()=>promoteNativeV1(box.store,{flight:"",nowMs:1})).toThrow();
 expect(()=>promoteNativeV1(box.store,{flight:"flight-86",sha256:"9".repeat(64)})).toThrow();
 expect(promoteNativeV1(box.store,{flight:"flight-87",sha256:sha(second),nowMs:installedAt+70_000}).promoted).toBe(true);
 expect((await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,installedAt+80_000)).action).toBe("staged");
});''','nativePromotionProofV1(row)')
# ---- TS code
edit(J,'upgradeAfterMilliseconds:120_000,','upgradeAfterMilliseconds:120_000,promotion:Object.freeze({file:"promoted.json",maximumBytes:2048,proofPrefix:"promotion/v1"}),','promotion:Object.freeze({file:"promoted.json"')
edit(J,'export function nativeRecordsV1(store,target){','''/** 🏷️ The proof of a promotion marker (`Promotion` of the native schema, twin of `promotion_proof`): sha256 of the UTF-8 text of the proof prefix, target, sha256, source digest (empty when null), flight and promotion time joined by NUL.
 * @see ../🔄️native/🧪️tests/🧫️fixtures/🔣️.json `proof` */
export const nativePromotionProofV1=({target,sha256,sourceDigest,flight,promotedAtMs})=>sha(Buffer.from([nativePublicationV1.promotion.proofPrefix,target,sha256,sourceDigest??"",flight,String(promotedAtMs)].join("\\0")));

/** 🏅️ Whether `marker` promotes `record` (twin of `promotion_holds`): exactly the members of `Promotion`, version 1, the target, sha256 and source digest of the record, and the proof of its fields.
 * @see ../🔄️native/🧪️tests/🧫️fixtures/🔣️.json `promotion` */
export function nativePromotionHoldsV1(record,marker){
 if(marker===null||typeof marker!=="object"||Array.isArray(marker))return false;
 const members=["version","target","sha256","sourceDigest","flight","promotedAtMs","proof"];
 if(Object.keys(marker).length!==members.length||!members.every(name=>Object.hasOwn(marker,name)))return false;
 if(marker.version!==1||typeof marker.flight!=="string"||marker.flight===""||marker.flight.length>128||!Number.isInteger(marker.promotedAtMs)||marker.promotedAtMs<1)return false;
 if(marker.target!==record.target||marker.sha256!==record.sha256||marker.sourceDigest!==record.sourceDigest||!hex64V1(marker.proof))return false;
 return marker.proof===nativePromotionProofV1(marker);
}

const nativeMarkerOfV1=directory=>{try{const file=join(directory,nativePublicationV1.promotion.file);return statSync(file).size>nativePublicationV1.promotion.maximumBytes?null:JSON.parse(readFileSync(file,"utf8"));}catch{return null;}};

/** 🚀️ The one verb of a landed flight: promotes the published native binary `sha256` (default the newest record) of `target` by writing its marker `promoted.json` into the record directory by a rename; a record that already holds a marker stays. Throws for an empty flight or a record the store does not hold.
 * @see ../🔄️native/📤️publication/🦀️.rs `promote` */
export function promoteNativeV1(store,{target=targetV1(),sha256,flight,nowMs=Date.now()}){
 if(typeof flight!=="string"||flight===""||flight.length>128)throw Error("a promotion names its flight");
 const held=nativeRecordsV1(store,target),row=sha256===undefined?held[0]:held.find(item=>item.sha256===sha256);
 if(row===undefined)throw Error(`no published native binary${sha256===undefined?"":` ${sha256.slice(0,12)}`} of ${target}`);
 if(row.promoted)return {promoted:false,already:true,target,sha256:row.sha256};
 const marker={version:1,target,sha256:row.sha256,sourceDigest:row.sourceDigest,flight,promotedAtMs:nowMs,proof:""};
 marker.proof=nativePromotionProofV1(marker);
 const file=join(row.directory,nativePublicationV1.promotion.file),part=`${file}.${process.pid}.tmp`;
 try{writeFileSync(part,`${JSON.stringify(marker)}\\n`);renameSync(part,file);}catch(error){rmSync(part,{force:true});throw error;}
 return {promoted:true,already:false,target,sha256:row.sha256};
}

export function nativeRecordsV1(store,target){''','export function promoteNativeV1')
edit(J,'  if(nativeRecordValidV1(row,target))found.push({...row,directory:join(base,name)});','  if(nativeRecordValidV1(row,target))found.push({...row,directory:join(base,name),promoted:nativePromotionHoldsV1(row,nativeMarkerOfV1(join(base,name)))});','promoted:nativePromotionHoldsV1(row,nativeMarkerOfV1')
edit(J,'''   return nativeRecordValidV1(row,target)?{...row,directory:join(base,name)}:undefined;''','''   if(!nativeRecordValidV1(row,target))return undefined;
   let marker=null;try{const markerFile=join(base,name,policy.promotion.file);if((await timed(fs.stat(markerFile),milliseconds)).size<=policy.promotion.maximumBytes)marker=JSON.parse(await timed(fs.readFile(markerFile,"utf8"),milliseconds));}catch{}
   return {...row,directory:join(base,name),promoted:nativePromotionHoldsV1(row,marker)};''','let marker=null;try{const markerFile')
edit(J,'held=own.filter(row=>nowMs-row.publishedAtMs<=nativePublicationV1.maximumAgeMilliseconds)','held=own.filter(row=>row.promoted===true&&nowMs-row.publishedAtMs<=nativePublicationV1.maximumAgeMilliseconds)','held=own.filter(row=>row.promoted===true&&')
edit(J,' if(command==="stage-native"){',''' if(command==="promote"){
  const flight=option(argv,"flight"),given=option(argv,"target"),digest=option(argv,"sha256"),store=option(argv,"store")??readJson(join(entry,"entry.json"))?.store;
  if(flight===undefined||typeof store!=="string"||store===""||(digest!==undefined&&given===undefined)){process.stderr.write("promote needs --flight <id>, a store (--store <path> or the one of the entry) and --target <target> with --sha256\\n");return 2;}
  const base=join(store,...nativePublicationV1.directory);let targets=[given];
  if(given===undefined)try{targets=readdirSync(base).filter(name=>!name.startsWith("."));}catch{targets=[];}
  const results=targets.map(target=>{try{return promoteNativeV1(store,{target,sha256:digest,flight});}catch(error){return {promoted:false,already:false,target,reason:text(error)};}});
  process.stdout.write(`${JSON.stringify({results})}\\n`);
  return results.some(row=>row.reason!==undefined)||results.length===0?3:0;
 }
 if(command==="stage-native"){''','if(command==="promote"){')
# ---- Rust
edit(PUB,'pub struct Record { pub target: String, pub sha256: String, pub bytes: u64, pub source_digest: Option<String>, pub generation: Option<String>, pub published_ms: u64, pub publisher: String, pub directory: PathBuf }','pub struct Record { pub target: String, pub sha256: String, pub bytes: u64, pub source_digest: Option<String>, pub generation: Option<String>, pub published_ms: u64, pub publisher: String, pub directory: PathBuf, pub promoted: bool }','pub directory: PathBuf, pub promoted: bool }')
s=open(PUB,encoding="utf-8").read()
if "promoted: false" not in s:
    i=s.index("Some(Record { target: value")
    j=s.index("})",i)
    s=s[:j]+", promoted: false"+s[j:]
    open(PUB,"w",encoding="utf-8").write(s)
edit(PUB,'fn valid_target(target: &str) -> bool {','''static PROMOTION: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let schema = json!({"definitions": ROOT["definitions"], "$ref": "#/definitions/Promotion"});
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("native promotion schema")
});

/// 🏷️ The proof of a promotion marker (`Promotion` of the schema, twin of `nativePromotionProofV1`): sha256 of the proof prefix, target, sha256, source digest (empty when none), flight and promotion time joined by NUL.
/// @see ../../🧪️tests/🧫️fixtures/🔣️.json `proof`
pub fn promotion_proof(target: &str, sha256: &str, source_digest: Option<&str>, flight: &str, promoted_ms: u64) -> String {
    let prefix = ROOT["definitions"]["Publication"]["const"]["promotion"]["proofPrefix"].as_str().expect("promotion proof prefix");
    sha256_hex(format!("{prefix}\\0{target}\\0{sha256}\\0{}\\0{flight}\\0{promoted_ms}", source_digest.unwrap_or("")).as_bytes())
}

/// 🏅️ Whether `marker` promotes `record` (twin of `nativePromotionHoldsV1`): a marker of the shape of `Promotion` that names the target, sha256 and source digest of the record and carries the proof of its fields.
/// @see ../../🧪️tests/🧫️fixtures/🔣️.json `promotion`
pub fn promotion_holds(record: &Record, marker: &Value) -> bool {
    if !marker.is_object() || PROMOTION.validate_json(&marker.to_string()).is_err() { return false; }
    let source = marker["sourceDigest"].as_str();
    marker["target"] == record.target.as_str() && marker["sha256"] == record.sha256.as_str() && source == record.source_digest.as_deref()
        && marker["proof"].as_str() == Some(promotion_proof(&record.target, &record.sha256, source, marker["flight"].as_str().unwrap_or(""), marker["promotedAtMs"].as_u64().unwrap_or(0)).as_str())
}

fn marker_of(directory: &Path) -> Value {
    let limit = ROOT["definitions"]["Publication"]["const"]["promotion"]["maximumBytes"].as_u64().unwrap_or(0);
    let mut text = String::new();
    let read = fs::File::open(directory.join(policy_promotion_file())).and_then(|file| file.take(limit.saturating_add(1)).read_to_string(&mut text));
    if read.is_err() || text.len() as u64 > limit { return Value::Null; }
    serde_json::from_str(&text).unwrap_or(Value::Null)
}

fn policy_promotion_file() -> String { ROOT["definitions"]["Publication"]["const"]["promotion"]["file"].as_str().expect("promotion file").to_owned() }

/// 🚀️ The verb of a landed flight (twin of `promoteNativeV1`): writes the marker of the binary `sha256` (default the newest record) of `target` into its record directory by a rename; `Ok(false)` when it was promoted already.
pub fn promote(store: &Path, target: &str, sha256: Option<&str>, flight: &str, now: u64) -> Result<bool, String> {
    if flight.is_empty() || flight.len() > 128 { return Err("a promotion names its flight".to_owned()); }
    let held = records(store, target);
    let record = match sha256 { None => held.first(), Some(wanted) => held.iter().find(|record| record.sha256 == wanted) }.ok_or_else(|| format!("no published native binary of {target}"))?;
    if record.promoted { return Ok(false); }
    let proof = promotion_proof(target, &record.sha256, record.source_digest.as_deref(), flight, now);
    let marker = json!({"version": 1, "target": target, "sha256": record.sha256, "sourceDigest": record.source_digest, "flight": flight, "promotedAtMs": now, "proof": proof});
    let (file, part) = (record.directory.join(policy_promotion_file()), record.directory.join(format!("{}.{}.tmp", policy_promotion_file(), std::process::id())));
    fs::write(&part, format!("{marker}\\n")).and_then(|()| fs::rename(&part, &file)).map_err(|error| { let _ = fs::remove_file(&part); format!("the promotion cannot be written: {error}") })?;
    Ok(true)
}

fn valid_target(target: &str) -> bool {''','pub fn promotion_proof(')
edit(PUB,'        let record = parse(&serde_json::from_str(&text).ok()?, base.join(&name))?;\n        (record.target == target).then_some(record)','        let mut record = parse(&serde_json::from_str(&text).ok()?, base.join(&name))?;\n        record.promoted = promotion_holds(&record, &marker_of(&base.join(&name)));\n        (record.target == target).then_some(record)','record.promoted = promotion_holds(')
edit(PUB,'records.iter().filter(|record| now.saturating_sub(record.published_ms) <= age).collect();','records.iter().filter(|record| record.promoted && now.saturating_sub(record.published_ms) <= age).collect();','record.promoted && now.saturating_sub')
edit(NAT,'upgrade_from_store, upgrade_hold,','upgrade_from_store, upgrade_hold, promote, promotion_holds, promotion_proof,','promote, promotion_holds, promotion_proof')
# Rust tests
edit(PUBT,'generation: None, published_ms: record["publishedAtMs"]','generation: None, promoted: record["promoted"].as_bool().unwrap(), published_ms: record["publishedAtMs"]','promoted: record["promoted"].as_bool().unwrap()')
edit(PUBT,'generation: None, published_ms: 1, publisher: "g1-m01".to_owned(), directory: PathBuf::new() }','generation: None, published_ms: 1, publisher: "g1-m01".to_owned(), directory: PathBuf::new(), promoted: false }','directory: PathBuf::new(), promoted: false }')
edit(PUBT,'#[test]\nfn a_running_daemon_is_held_as_the_shared_hold_vectors_say() {','''#[test]
fn promotion_proofs_and_markers_follow_the_shared_vectors_and_a_flight_promotes_once() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["proof"].as_array().unwrap() {
        assert_eq!(promotion_proof(row["target"].as_str().unwrap(), row["sha256"].as_str().unwrap(), row["sourceDigest"].as_str(), row["flight"].as_str().unwrap(), row["promotedAtMs"].as_u64().unwrap()), row["proof"].as_str().unwrap(), "{}", row["name"]);
    }
    for row in fixture["promotion"].as_array().unwrap() {
        let record = Record { target: row["record"]["target"].as_str().unwrap().to_owned(), sha256: row["record"]["sha256"].as_str().unwrap().to_owned(), bytes: 1, source_digest: text(&row["record"]["sourceDigest"]), generation: None, published_ms: 1, publisher: "g1-m01".to_owned(), directory: PathBuf::new(), promoted: false };
        assert_eq!(promotion_holds(&record, &row["marker"]), row["holds"].as_bool().unwrap(), "{}", row["name"]);
    }
    let (store, scratch) = (temp("promotion-store"), temp("promotion-source"));
    let (machine, digest) = (super::super::target(), "a".repeat(64));
    let file = program(&scratch, "repo", "native binary");
    assert_eq!(publish(&store, &machine, &file, Some(&digest), None, "g1-m01", 1000), Ok(true));
    assert!(!records(&store, &machine)[0].promoted, "a published binary is not promoted");
    assert_eq!(upgrade(&records(&store, &machine), &Installed::default(), 2000), Upgrade::Absent, "an unpromoted record is never staged");
    assert_eq!(promote(&store, &machine, None, "flight-86", 3000), Ok(true));
    assert_eq!(promote(&store, &machine, None, "flight-86", 3001), Ok(false));
    assert!(records(&store, &machine)[0].promoted);
    assert!(matches!(upgrade(&records(&store, &machine), &Installed::default(), 4000), Upgrade::Stage(_)));
    assert!(promote(&store, &machine, None, "", 1).is_err());
    assert!(promote(&store, &machine, Some(&"9".repeat(64)), "flight-86", 1).is_err());
}

#[test]
fn a_running_daemon_is_held_as_the_shared_hold_vectors_say() {''','fn promotion_proofs_and_markers_follow_the_shared_vectors')
print("part2 ok")
