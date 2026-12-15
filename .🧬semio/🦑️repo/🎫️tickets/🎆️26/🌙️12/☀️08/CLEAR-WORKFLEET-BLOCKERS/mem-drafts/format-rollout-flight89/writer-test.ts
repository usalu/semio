
test("the release receipt names the grant format its binary reads, the one the host capacity schema it was built from declares",()=>{
 expect(repoReleaseGrantFormatV1).toBe(capacitySchema.definitions.Protocol.const.grantFormat);
 const digest=(seed:string)=>seed.repeat(64).slice(0,64),binary={name:process.platform==="win32"?"repo.exe":"repo",sha256:digest("a"),bytes:1024};
 const receipt={version:1,source:digest("1"),lock:digest("2"),configuration:digest("3"),toolchain:digest("4"),toolchainIdentity:digest("5"),recipe:digest("6"),plan:digest("7"),observation:digest("8"),grantFormat:repoReleaseGrantFormatV1,binary};
 expect(new Ajv({strict:false}).compile(schema)(receipt)).toBe(true);
 expect(verifyNativeReleaseReceiptV1(JSON.stringify(receipt)+"\n",process.platform,binary.sha256,binary.bytes).grantFormat).toBe(repoReleaseGrantFormatV1);
});
