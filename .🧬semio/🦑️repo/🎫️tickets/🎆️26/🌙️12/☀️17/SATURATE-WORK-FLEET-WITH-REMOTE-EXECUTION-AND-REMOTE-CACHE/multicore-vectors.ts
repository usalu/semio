import {createPrivateKey,createPublicKey,sign} from "node:crypto";
import {writeFileSync} from "node:fs";
const pkcs8=(seed:string)=>createPrivateKey({key:Buffer.concat([Buffer.from("302e020100300506032b657004220420","hex"),Buffer.from(seed,"hex")]),format:"der",type:"pkcs8"});
const spki=(key:ReturnType<typeof pkcs8>)=>createPublicKey(key).export({type:"spki",format:"der"}).toString("base64url");
const seeds={rfc1:"9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60",rfc2:"4ccd089b28ff96da9db6c346ec114e0f5b8a319f35aba624da8cf6ed4fb8a6fb"};
const k1=pkcs8(seeds.rfc1),k2=pkcs8(seeds.rfc2),p1=spki(k1),p2=spki(k2);
const signed=(key:typeof k1,text:string)=>sign(null,Buffer.from(text),key);
const text="semio-fleet-v1\ncache\ng1-m01\ncache-read\n1766174400000\nAAAAAAAAAAAAAAAAAAAAAA\nGET\n/semio/cas/"+"ab".repeat(32)+"\n-";
const good=signed(k1,text),flip=(bytes:Buffer,at:number,mask:number)=>{const copy=Buffer.from(bytes);copy[at]^=mask;return copy;};
const L=(1n<<252n)+27742317777372353535851937790883648493n,s=BigInt("0x"+Buffer.from(good.subarray(32)).reverse().toString("hex")),big=s+L,bigBytes=Buffer.from(big.toString(16).padStart(64,"0"),"hex").reverse();
const rfc1="e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b",rfc2="92a009a9f0d4cab8720e820b5f642540a2b27b5416503f8fb3762223ebdb69da085ac1e43e15996e458f3613d0f11d8c387b2eaeb4302aeeb00d291612bb0c00";
if(signed(k1,"").toString("hex")!==rfc1||signed(k2,"r").toString("hex")!==rfc2)throw Error("RFC 8032 vectors differ");
const cases=[
 {name:"RFC 8032 section 7.1 test 1: empty message",publicKey:p1,message:"",signature:signed(k1,"").toString("base64url"),expected:true},
 {name:"RFC 8032 section 7.1 test 2: one byte message",publicKey:p2,message:"r",signature:signed(k2,"r").toString("base64url"),expected:true},
 {name:"a signed request text of the fleet",publicKey:p1,message:text,signature:good.toString("base64url"),expected:true},
 {name:"the same signature over a text that differs in one character",publicKey:p1,message:text.replace("GET","PUT"),signature:good.toString("base64url"),expected:false},
 {name:"a signature of another key",publicKey:p2,message:text,signature:good.toString("base64url"),expected:false},
 {name:"one flipped bit in R",publicKey:p1,message:text,signature:flip(good,3,1).toString("base64url"),expected:false},
 {name:"one flipped bit in S",publicKey:p1,message:text,signature:flip(good,40,4).toString("base64url"),expected:false},
 {name:"S plus the group order (malleable form)",publicKey:p1,message:text,signature:Buffer.concat([good.subarray(0,32),bigBytes]).toString("base64url"),expected:false},
 {name:"a signature of 63 bytes",publicKey:p1,message:text,signature:good.subarray(0,63).toString("base64url"),expected:false},
 {name:"an empty signature",publicKey:p1,message:text,signature:"",expected:false},
 {name:"a signature that is not base64url",publicKey:p1,message:text,signature:"!!!",expected:false},
 {name:"a message with non-ASCII text",publicKey:p2,message:"héllo wörld ✓ 🧵",signature:signed(k2,"héllo wörld ✓ 🧵").toString("base64url"),expected:true},
 {name:"a long message",publicKey:p2,message:"x".repeat(5000),signature:signed(k2,"x".repeat(5000)).toString("base64url"),expected:true},
];
writeFileSync(process.argv[2]!,`{\n  "version": 1,\n  "name": "Signature pool: (public key, text, signature) in, verdict out (language-agnostic)",\n  "cases": [\n${cases.map(row=>"    "+JSON.stringify(row)).join(",\n")}\n  ]\n}\n`);
