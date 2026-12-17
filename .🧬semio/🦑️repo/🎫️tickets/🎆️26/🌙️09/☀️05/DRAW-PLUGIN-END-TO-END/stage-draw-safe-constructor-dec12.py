"""🧪 Share one validated vector constructor without a nested whole-job handoff."""
from pathlib import Path
import hashlib
p=Path(__file__).resolve().parent
base=p/'🗑️generated/draw-scene-phase-safe-stack-dec12.rs'
assert hashlib.sha256(base.read_bytes()).hexdigest()=='f63fdd67edf896ef314f8b3d04fd3772dd37d9663d951bfbab7f2d6ca36891b7'
s=base.read_text()
start=s.index(" fn from_source(source:DocumentVectorSource<'a>")
end=s.index(' /// 🔐️ Owns the genuine immutable store read',start)
old=s[start:end]
struct=old[old.index('Ok(Self{')+3:old.index('})\n }')+1]
assert struct.startswith('Self{') and 'source:None' in struct
struct=struct.replace('source:None','source')
new=""" fn from_source(source:DocumentVectorSource<'a>,limits:DocumentSceneLimits,algorithms:DocumentAlgorithmLimits)->Result<Self,DocumentSceneError>{let preparation=Self::prepare_source(source.document(),limits,algorithms)?;Ok(Self::assemble(Some(source),preparation,limits,algorithms))}
 /// 👁️ Stores only preparation positions while the caller retains real root and asset custody.
 pub fn from_scene_source(document:&impl DrawingSceneSource,limits:DocumentSceneLimits,algorithms:DocumentAlgorithmLimits)->Result<Self,DocumentSceneError>{let preparation=Self::prepare_source(document,limits,algorithms)?;Ok(Self::assemble(None,preparation,limits,algorithms))}
 fn prepare_source(document:&impl DrawingSceneSource,limits:DocumentSceneLimits,algorithms:DocumentAlgorithmLimits)->Result<DocumentSceneCursor,DocumentSceneError>{if !(1..=1000000000).contains(&algorithms.max_work){return Err(invalid("Invalid document vector work limit"));}let preparation=DocumentSceneCursor::new(document,limits)?;DocumentBooleanJob::validate_limits(algorithms.booleans)?;DocumentTraceJob::validate_limits(algorithms.trace)?;Ok(preparation)}
 fn assemble(source:Option<DocumentVectorSource<'a>>,preparation:DocumentSceneCursor,limits:DocumentSceneLimits,algorithms:DocumentAlgorithmLimits)->Self{"""+struct+"""}
"""
s=s[:start]+new+s[end:]
out=p/'🗑️generated/draw-scene-safe-constructor-dec12.rs';out.write_text(s)
print('candidate',hashlib.sha256(out.read_bytes()).hexdigest())
