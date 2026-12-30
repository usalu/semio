import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {readVerifiedNativeExpectedV1,verifyNativeExpectedV1} from './native-policy-authority.ts';
const file=process.argv[2];if(!file)throw Error('fixture path required');
const fixture=JSON.parse(await readFile(file,'utf8'));
for(const c of fixture.cases){let active=c.anchor.active,now=c.anchor.nowMs;const scope={group:c.anchor.group,issuer:c.anchor.issuer,authorityKey:c.anchor.authorityKey,acceptedSourceCutSha256:c.anchor.sourceCutSha256,maximumAgeMs:c.anchor.maximumAgeMs,isCurrent:()=>active};const proof=await verifyNativeExpectedV1(c.document,c.signature,scope,()=>now);assert.equal(proof!==undefined,c.accepts,c.name);if(proof){assert(readVerifiedNativeExpectedV1(proof));active=false;assert.equal(readVerifiedNativeExpectedV1(proof),undefined);active=true;assert.equal(readVerifiedNativeExpectedV1(proof),undefined);const fresh=await verifyNativeExpectedV1(c.document,c.signature,scope,()=>now);assert(fresh);now=JSON.parse(c.document).expiresAtMs;assert.equal(readVerifiedNativeExpectedV1(fresh),undefined);now=c.anchor.nowMs;assert.equal(readVerifiedNativeExpectedV1(fresh),undefined);}}
console.log(JSON.stringify({actualTypeScriptAuthority:fixture.cases.length,revocationAndExpiryRemainInvalid:true,allMatched:true}));
