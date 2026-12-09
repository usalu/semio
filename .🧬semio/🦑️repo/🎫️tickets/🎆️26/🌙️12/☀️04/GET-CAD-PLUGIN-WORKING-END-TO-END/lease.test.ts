import assert from "node:assert/strict";
async function run(lease: boolean) {
 const child=Bun.spawn([process.env.SEMIO_REPO_BINARY||"repo","cache","gc","--dry-run","--area=cargo-unit-hashes","--store=.","--language=en",...(lease?["--lease"]:[])],{stdin:"pipe",stdout:"pipe",stderr:"pipe"});
 child.stdin.write('{"type":"invalid"}\n');child.stdin.end();
 const [stdout,stderr,status]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited]);return {stdout,stderr,status};
}
const ordinary=await run(false);assert.equal(ordinary.status,0);assert.match(ordinary.stdout,/cargo-unit-hashes/);
const lease=await run(true);assert.equal(lease.status,2,lease.stdout+lease.stderr);assert.deepEqual(JSON.parse(lease.stdout),{type:"refused",reason:"invalid-request"});
